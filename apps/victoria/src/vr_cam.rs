//! VR camera and controller arm IK for the Classic engine (`VICKI_VR=1`).
//!
//! Hooks `CViewportGame::PropagateFromCamFrame` (`victoria-game` `Hooks::vr_cam`), a reduced port
//! of larp-vr's `crates/larp-hle/src/vrcam.rs` (GPL-3.0-or-later, see `docs/credits.md`):
//!
//! - **On foot:** the camera's right, forward and up rows are set to larp-vr's level first-person
//!   basis from an anchor yaw and the OpenXR head yaw and pitch (`level_basis`, `FP_ANCHOR`), not
//!   rotated by adding an offset to the game camera. The anchor yaw follows the title camera's own
//!   yaw changes (mouse, stick, scripted) when they are small and reseeds on a camera cut; zoomed
//!   optics (FOV under 30 degrees) keep the title's camera FOV and pitch changes. The camera
//!   position row `frame[3]` moves with the headset's 6DoF offset along level axes, and the
//!   applied delta goes to `victoria_vr::arms::camera` for the arm IK.
//! - **In a vehicle or a cinematic camera:** the game camera basis is turned in place by the head
//!   yaw and pitch (around the camera's up and right axes), and the 6DoF offset moves along the
//!   camera's own axes.
//! - Outside scopes, the vertical FOV at `frame + 0x50` is set to the headset's FOV and the
//!   near-field camera DoF at `frame + 0xA0` is turned off. The applied head pose goes back to
//!   `victoria-vr` so the stereo warp and the OpenXR projection pose match the camera that made
//!   the picture.
//! - The title's global published `camFrame` (`base + 0x0A02_CF40`, position at `+0x30`) moves by
//!   the same 6DoF delta, with the previous delta removed first when the title has not rewritten
//!   it. Hair and cloth groom read that frame, so they render at the same eye position as the
//!   world (fixes the hair that floated high with the 6DoF camera).
//! - **Controller arms and held props:** detours the two player palette builders and the attached
//!   prop matrix callback to `victoria_vr::arms` (ported from larp-vr's `arm_ik.rs`, `gunplay.rs`
//!   and `body.rs`), with the title's `prop_lookup` as the entity lookup. The arm IK runs only when
//!   the OpenXR worker publishes controller grip poses and the title is in first person on foot.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

static ORIG: AtomicUsize = AtomicUsize::new(0);
static BASE: AtomicUsize = AtomicUsize::new(0);

/// RVA of the title's global published `camFrame` (read by hair/cloth/groom).
const GLOBAL_CAM_FRAME_RVA: usize = 0x0A02_CF40;

type PropagateCamFrameFn = unsafe extern "C" fn(*mut [[f32; 4]; 4], *mut u8, *mut u8);

#[inline]
fn wrap_pi(mut a: f32) -> f32 {
    while a > std::f32::consts::PI {
        a -= std::f32::consts::TAU;
    }
    while a < -std::f32::consts::PI {
        a += std::f32::consts::TAU;
    }
    a
}

/// First-person camera anchor: the drawn yaw is `anchor_yaw + head yaw`, the drawn pitch
/// `anchor_pitch + head pitch`; the anchor yaw follows the title camera's own yaw changes and is
/// reseeded when the title camera cuts far away from the drawn yaw.
#[derive(Clone, Copy)]
struct FpAnchor {
    anchor_yaw: f32,
    anchor_pitch: f32,
    prev_gta_yaw: f32,
    prev_gta_pitch: f32,
    prev_drawn_yaw: f32,
    zoomed: bool,
}

static FP_ANCHOR: Mutex<Option<FpAnchor>> = Mutex::new(None);
/// Last `(written_pos, applied_delta)` written to the global `camFrame` position so the previous
/// delta can be removed without drift (`larp-vr` `LAST_GLOBAL_SHIFT`).
static LAST_GLOBAL_SHIFT: Mutex<Option<([f32; 3], [f32; 3])>> = Mutex::new(None);

/// Rolls the first-person anchor with the title camera (`gta_yaw`, `gta_pitch`): the anchor yaw
/// moves by the title camera's yaw change, the anchor pitch by its small pitch changes (mouse /
/// stick elevation; jumps over 0.8 rad are treated as camera cuts and not baked in). Leaving a
/// zoomed optic rebases the anchor on the direction the scope was aiming and levels the pitch.
fn update_fp_anchor(
    slot: &mut Option<FpAnchor>,
    gta_yaw: f32,
    gta_pitch: f32,
    hd_yaw: f32,
    hd_pitch: f32,
    zoomed_optic: bool,
) -> (f32, f32) {
    let yaw = wrap_pi(hd_yaw);
    let pitch_in = hd_pitch.clamp(-1.45, 1.45);
    let a = match *slot {
        Some(mut prev) if wrap_pi(gta_yaw - prev.prev_gta_yaw).abs() < 1.2 => {
            if prev.zoomed != zoomed_optic {
                prev.anchor_yaw = wrap_pi(prev.prev_drawn_yaw - yaw);
                prev.anchor_pitch = 0.0;
                prev.prev_gta_pitch = gta_pitch;
                prev.zoomed = zoomed_optic;
            } else {
                let dg = wrap_pi(gta_yaw - prev.prev_gta_yaw);
                let cur_drawn = wrap_pi(prev.anchor_yaw + yaw);
                let cur_div = wrap_pi(cur_drawn - gta_yaw);
                let forced_spin_away = cur_div.abs() > 1.30 && (dg * cur_div) < -1e-4;
                if dg.abs() > 1e-5 || forced_spin_away {
                    prev.anchor_yaw = wrap_pi(prev.anchor_yaw + dg);
                }
                let dgp = gta_pitch - prev.prev_gta_pitch;
                if dgp.is_finite() && dgp.abs() > 1e-6 && dgp.abs() < 0.8 {
                    prev.anchor_pitch = (prev.anchor_pitch + dgp).clamp(-1.45, 1.45);
                }
            }
            prev.prev_gta_yaw = gta_yaw;
            prev.prev_gta_pitch = gta_pitch;
            prev
        }
        _ => FpAnchor {
            anchor_yaw: wrap_pi(gta_yaw - yaw),
            anchor_pitch: 0.0,
            prev_gta_yaw: gta_yaw,
            prev_gta_pitch: gta_pitch,
            prev_drawn_yaw: gta_yaw,
            zoomed: zoomed_optic,
        },
    };
    let target_yaw = wrap_pi(a.anchor_yaw + yaw);
    let target_pitch = (a.anchor_pitch + pitch_in).clamp(-1.45, 1.45);
    *slot = Some(FpAnchor { prev_drawn_yaw: target_yaw, ..a });
    (target_yaw, target_pitch)
}

/// A camera's right, forward and up without roll at `yaw` and `pitch`; the fourth column of each
/// row stays (`larp-vr` `level_basis`).
fn level_basis(f: &[[f32; 4]; 4], yaw: f32, pitch: f32) -> [[f32; 4]; 3] {
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    [
        [sy, -cy, 0.0, f[0][3]],
        [cy * cp, sy * cp, sp, f[1][3]],
        [-cy * sp, -sy * sp, cp, f[2][3]],
    ]
}

/// Turns the camera basis in place (vehicles and cinematic cameras): yaw around the camera's up,
/// pitch around the turned right axis. The position row `f[3]` is left alone.
fn look(f: &mut [[f32; 4]; 4], yaw: f32, pitch: f32) -> bool {
    let [fx, fy, fz, _] = f[1];
    let horizontal = fx.hypot(fy);
    if horizontal <= 1e-4 || !horizontal.is_finite() || !fz.is_finite() || !yaw.is_finite() || !pitch.is_finite() {
        return false;
    }
    let length = horizontal.hypot(fz);
    let right = [fy / horizontal, -fx / horizontal, 0.0];
    let forward = [fx / length, fy / length, fz / length];
    let up = [right[1] * forward[2], -right[0] * forward[2], horizontal / length];
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    for i in 0..3 {
        let turned = forward[i] * cy - right[i] * sy;
        f[0][i] = right[i] * cy + forward[i] * sy;
        f[1][i] = turned * cp + up[i] * sp;
        f[2][i] = up[i] * cp - turned * sp;
    }
    true
}

/// Moves the camera position with the headset's room-scale offset (camera-local right, up, back,
/// metres). On foot (`level`) the horizontal axes stay level, so looking down does not move the
/// camera into the player's own body; otherwise the camera's own axes are used. Returns the
/// world-space position delta applied.
fn shift(f: &mut [[f32; 4]; 4], offset: [f32; 3], level: bool) -> [f32; 3] {
    if !offset.iter().all(|v| v.is_finite()) {
        return [0.0; 3];
    }
    let local = [
        offset[0].clamp(-1.25, 1.25),
        offset[1].clamp(-1.25, 1.25),
        offset[2].clamp(-1.25, 1.25),
    ];
    if local == [0.0, 0.0, 0.0] {
        return [0.0; 3];
    }
    let axis = |v: [f32; 4]| [v[0], v[1], v[2]];
    let (right, forward, up) = if level {
        let fx = f[1][0];
        let fy = f[1][1];
        let horizontal = fx.hypot(fy);
        if horizontal > 1e-4 && horizontal.is_finite() {
            ([fy / horizontal, -fx / horizontal, 0.0], [fx / horizontal, fy / horizontal, 0.0], [0.0, 0.0, 1.0])
        } else {
            (axis(f[0]), axis(f[1]), axis(f[2]))
        }
    } else {
        (axis(f[0]), axis(f[1]), axis(f[2]))
    };
    let mut total = [0.0f32; 3];
    for i in 0..3 {
        let d = right[i] * local[0] + up[i] * local[1] - forward[i] * local[2];
        f[3][i] += d;
        total[i] += d;
    }
    total
}

/// Adds the 6DoF delta to the title's global published `camFrame` position so hair, cloth and
/// groom stay at the camera's place. The previous delta is removed first when the global frame
/// still holds the position we wrote (`larp-vr` `LAST_GLOBAL_SHIFT`).
fn sync_global_cam_position(total_delta: [f32; 3]) {
    if !total_delta.iter().all(|v| v.is_finite()) || total_delta == [0.0; 3] {
        return;
    }
    let base = BASE.load(Ordering::Acquire);
    if base == 0 {
        return;
    }
    let gpos_ptr = (base + GLOBAL_CAM_FRAME_RVA + 0x30) as *mut [f32; 3];
    let mut gpos = unsafe { gpos_ptr.read_unaligned() };
    if !gpos.iter().all(|v| v.is_finite()) {
        return;
    }
    let mut last = LAST_GLOBAL_SHIFT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((prev_written, prev_delta)) = *last {
        let err: f32 = (0..3).map(|i| (gpos[i] - prev_written[i]).abs()).sum();
        if err < 1e-3 {
            for i in 0..3 {
                gpos[i] -= prev_delta[i];
            }
        }
    }
    for i in 0..3 {
        gpos[i] += total_delta[i];
    }
    unsafe { gpos_ptr.write_unaligned(gpos) };
    *last = Some((gpos, total_delta));
}

fn apply_vr(frame: *mut [[f32; 4]; 4]) {
    let f = unsafe { &mut *frame };
    let in_vehicle = victoria_hle::vehicle::seat() != victoria_hle::vehicle::Seat::None;
    let cinematic = victoria_hle::vehicle::is_cinematic_camera_active();
    victoria_vr::arms::vr::set_in_vehicle(in_vehicle);
    victoria_vr::arms::vr::set_cinematic_camera_active(cinematic);
    if !victoria_vr::head_active() {
        *FP_ANCHOR.lock().unwrap_or_else(|e| e.into_inner()) = None;
        return;
    }
    let fov_ptr = unsafe { (frame as *mut u8).add(0x50).cast::<f32>() };
    let cur_fov = unsafe { fov_ptr.read_unaligned() };
    let vr_fov = victoria_vr::cam_fov_deg();
    // A magnifying optic: the title's own lens (FOV under 30 degrees) is kept.
    let zoomed_optic = cur_fov.is_finite() && cur_fov >= 1.0 && cur_fov < 30.0;
    if !zoomed_optic {
        let dof = unsafe { (frame as *mut u8).add(0xA0).cast::<f32>() };
        unsafe { dof.write_unaligned(0.0) };
        if cur_fov.is_finite() && cur_fov >= 30.0 && vr_fov >= 55.0 {
            unsafe { fov_ptr.write_unaligned(vr_fov) };
        }
    }
    let yaw = victoria_vr::head_yaw();
    let pitch = victoria_vr::head_pitch();
    let roll = victoria_vr::head_roll();
    let mut total_delta = [0.0f32; 3];
    if !in_vehicle && !cinematic {
        let gta_yaw = f[1][1].atan2(f[1][0]);
        let gta_pitch = f[1][2].clamp(-1.0, 1.0).asin();
        if gta_yaw.is_finite() && gta_pitch.is_finite() {
            let (target_yaw, target_pitch) = {
                let mut guard = FP_ANCHOR.lock().unwrap_or_else(|e| e.into_inner());
                update_fp_anchor(&mut guard, gta_yaw, gta_pitch, yaw, pitch, zoomed_optic)
            };
            if target_yaw.is_finite() && target_pitch.is_finite() {
                let basis = level_basis(f, target_yaw, target_pitch);
                f[..3].copy_from_slice(&basis);
                total_delta = shift(f, victoria_vr::head_offset(), true);
                victoria_vr::note_camera_pose(yaw, pitch, roll);
                victoria_vr::arms::camera(*f, total_delta);
            }
        }
    } else {
        *FP_ANCHOR.lock().unwrap_or_else(|e| e.into_inner()) = None;
        if look(f, yaw, pitch) {
            total_delta = shift(f, victoria_vr::head_offset(), false);
        }
        victoria_vr::note_camera_pose(yaw, pitch, roll);
        victoria_vr::arms::camera(*f, total_delta);
    }
    sync_global_cam_position(total_delta);
}

unsafe extern "C" fn propagate_cam_frame(frame: *mut [[f32; 4]; 4], cam: *mut u8, vp: *mut u8) {
    if !frame.is_null() {
        apply_vr(frame);
    }
    let orig: PropagateCamFrameFn =
        unsafe { std::mem::transmute(ORIG.load(Ordering::Acquire)) };
    unsafe { orig(frame, cam, vp) };
}

// ---- Arm IK and held prop callbacks (`victoria_vr::arms`, larp-vr's callbacks) ----

static ARM_BUILD: AtomicUsize = AtomicUsize::new(0);
static ARM_BUILD_ALT: AtomicUsize = AtomicUsize::new(0);
static PROP_MATRIX: AtomicUsize = AtomicUsize::new(0);
static PROP_LOOKUP: AtomicUsize = AtomicUsize::new(0);

type BuildArmsFn = extern "system" fn(usize, usize, u32, usize, u16, u8, u8) -> usize;
type BuildArmsAltFn = extern "system" fn(usize, usize, usize, u32, u8) -> usize;
type RenderAttachmentFn = extern "system" fn(usize, *mut [[f32; 4]; 4], u8) -> u8;

extern "system" fn build_arms(s: usize, out: usize, flags: u32, remap: usize, count: u16, a: u8, b: u8) -> usize {
    let original: BuildArmsFn = unsafe { std::mem::transmute(ARM_BUILD.load(Ordering::Acquire)) };
    let pose = unsafe { victoria_vr::arms::before(s, out) };
    let result = original(s, out, flags, remap, count, a, b);
    drop(pose);
    result
}

extern "system" fn build_arms_alt(out: usize, s: usize, remap: usize, count: u32, flag: u8) -> usize {
    let original: BuildArmsAltFn = unsafe { std::mem::transmute(ARM_BUILD_ALT.load(Ordering::Acquire)) };
    let pose = unsafe { victoria_vr::arms::before(s, out) };
    let result = original(out, s, remap, count, flag);
    drop(pose);
    result
}

extern "system" fn render_attachment(entity: usize, out: *mut [[f32; 4]; 4], flag: u8) -> u8 {
    let original: RenderAttachmentFn = unsafe { std::mem::transmute(PROP_MATRIX.load(Ordering::Acquire)) };
    let result = original(entity, out, flag);
    if result != 0 && victoria_vr::active() && !out.is_null() {
        let lookup_addr = PROP_LOOKUP.load(Ordering::Acquire);
        if lookup_addr != 0 {
            // SAFETY: validated to be the title's `prop_lookup` entry point for this build.
            let lookup: extern "system" fn(u32) -> usize = unsafe { std::mem::transmute(lookup_addr) };
            unsafe { victoria_vr::arms::attached(entity, out, lookup) };
        }
    }
    result
}

/// Installs the arm IK palette hooks and the held-prop callback (`victoria-game` `Hooks::
/// arm_palettes`, `prop_matrix`, `prop_lookup`). Called after the camera hook is in place.
fn install_arms(blake3_hex: &str, base: usize) {
    let Some(h) = victoria_game::hooks::hooks(blake3_hex) else {
        return;
    };
    let (Some(palettes), Some(prop_matrix), Some(prop_lookup)) =
        (h.arm_palettes.as_ref(), h.prop_matrix.as_ref(), h.prop_lookup.as_ref())
    else {
        tracing::warn!("vr: no arm IK hooks for this build; controllers keep the title's arms");
        return;
    };
    for (i, (f, (callback, original))) in palettes.iter().zip([
        (build_arms as *const () as usize, &ARM_BUILD),
        (build_arms_alt as *const () as usize, &ARM_BUILD_ALT),
    ]).enumerate() {
        // SAFETY: the table is for this exact image, mapped at `base`, before title threads run.
        match unsafe { victoria_loader::detour(base + f.rva, &f.entry, f.rip_relative, callback, original) } {
            Ok(()) => {}
            Err(e) => {
                tracing::warn!(error = %e, palette = i, "vr: arm IK palette hook not placed; controllers keep the title's arms");
                return;
            }
        }
    }
    victoria_vr::arms::enable_for_title(base);
    tracing::info!("vr: arm IK palette hooks installed");
    let addr = base + prop_lookup.rva;
    // The lookup is called directly, never patched; its entry bytes must match first.
    if !unsafe { prop_lookup.entry.read(addr) }.is_some() {
        tracing::warn!("vr: skipping held props, incompatible attachment table");
        return;
    }
    PROP_LOOKUP.store(addr, Ordering::Release);
    // SAFETY: as for the palette hooks; the entry bytes are checked by the detour.
    match unsafe {
        victoria_loader::detour(
            base + prop_matrix.rva,
            &prop_matrix.entry,
            prop_matrix.rip_relative,
            render_attachment as *const () as usize,
            &PROP_MATRIX,
        )
    } {
        Ok(()) => tracing::info!("vr: skeletal IK prop callback ready"),
        Err(e) => tracing::warn!(error = %e, "vr: prop callback unavailable; held props stay with the title's hands"),
    }
}

/// Installs the camera and arm IK hooks when VR is on (`VICKI_VR=1`). `base` is the title image's
/// base.
pub fn install(blake3_hex: &str, base: usize) {
    if !victoria_vr::active() {
        return;
    }
    let Some(f) = victoria_game::hooks::hooks(blake3_hex).and_then(|h| h.vr_cam.as_ref()) else {
        tracing::warn!("vr: no camera hook for this build; head tracking is off");
        return;
    };
    BASE.store(base, Ordering::Release);
    // SAFETY: the table is for this exact image, mapped at `base`, before title threads run.
    match unsafe {
        victoria_loader::detour(
            base + f.rva,
            &f.entry,
            f.rip_relative,
            propagate_cam_frame as *const () as usize,
            &ORIG,
        )
    } {
        Ok(()) => tracing::info!(target = format_args!("{:#x}", base + f.rva), "vr: camera hook installed (head-look)"),
        Err(e) => {
            tracing::warn!(error = %e, "vr: camera hook not placed; head tracking is off");
            return;
        }
    }
    install_arms(blake3_hex, base);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity() -> [[f32; 4]; 4] {
        [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
    }

    #[test]
    fn yaw_positive_turns_left_and_pitch_positive_turns_up() {
        let mut f = identity();
        assert!(look(&mut f, std::f32::consts::FRAC_PI_2, 0.0));
        assert!((f[1][0] + 1.0).abs() < 1e-5, "forward turns toward -X (left): {:?}", f[1]);
        assert!(f[1][1].abs() < 1e-5);
        let mut g = identity();
        assert!(look(&mut g, 0.0, 0.25));
        assert!((g[1][2] - 0.25f32.sin()).abs() < 1e-5, "forward rises: {:?}", g[1]);
        assert!((g[1][1] - 0.25f32.cos()).abs() < 1e-5);
        let mut h = identity();
        h[0][3] = 12.5;
        h[1][3] = -3.0;
        h[2][3] = 7.25;
        assert!(look(&mut h, 0.4, -0.1));
        assert_eq!([h[0][3], h[1][3], h[2][3]], [12.5, -3.0, 7.25]);
    }

    #[test]
    fn head_offset_moves_position_along_level_axes() {
        let mut f = identity();
        f[3] = [10.0, 20.0, 30.0, 1.0];
        // identity basis: right +X, forward +Y, up +Z; OpenXR dz is 'back', so -0.3 moves forward.
        let delta = shift(&mut f, [0.2, 0.1, -0.3], true);
        assert!((delta[0] - 0.2).abs() < 1e-5 && (delta[1] - 0.3).abs() < 1e-5 && (delta[2] - 0.1).abs() < 1e-5, "{delta:?}");
        assert!((f[3][0] - 10.2).abs() < 1e-5, "{:?}", f[3]);
        assert!((f[3][1] - 20.3).abs() < 1e-5, "{:?}", f[3]);
        assert!((f[3][2] - 30.1).abs() < 1e-5, "{:?}", f[3]);
        assert_eq!([f[0][3], f[1][3], f[2][3]], [0.0, 0.0, 0.0]);
    }

    #[test]
    fn head_offset_stays_level_when_looking_down_and_ignores_garbage() {
        let mut f = identity();
        let basis = level_basis(&f, 0.0, -0.8);
        f[..3].copy_from_slice(&basis);
        let before = [f[3][0], f[3][1], f[3][2]];
        let delta = shift(&mut f, [0.0, 0.0, -0.3], true);
        assert!(delta[0] > 0.29 && delta[1].abs() < 1e-5 && delta[2].abs() < 1e-5, "{delta:?}");
        assert!((f[3][0] - (before[0] + delta[0])).abs() < 1e-4, "{:?}", f[3]);
        assert!((f[3][1] - before[1]).abs() < 1e-4 && (f[3][2] - before[2]).abs() < 1e-4, "{:?}", f[3]);
        let mut g = identity();
        assert_eq!(shift(&mut g, [f32::NAN, 1.0, 0.0], true), [0.0, 0.0, 0.0]);
        assert_eq!(g, identity());
    }

    #[test]
    fn straight_up_and_garbage_leave_the_basis_alone() {
        let mut f = identity();
        f[1] = [0.0, 0.0, 1.0, 0.0];
        let before = f;
        assert!(!look(&mut f, 1.0, 0.0));
        assert_eq!(f, before);
        let mut g = identity();
        assert!(!look(&mut g, f32::NAN, 0.0));
        assert_eq!(g, identity());
    }

    #[test]
    fn level_basis_is_rolled_free_and_keeps_row_positions() {
        let mut f = identity();
        f[0][3] = 1.0;
        f[1][3] = 2.0;
        f[2][3] = 3.0;
        let b = level_basis(&f, 0.0, 0.0);
        assert_eq!(b[0], [0.0, -1.0, 0.0, 1.0]);
        assert_eq!(b[1], [1.0, 0.0, 0.0, 2.0]);
        assert_eq!(b[2], [0.0, 0.0, 1.0, 3.0]);
        // Rolled game camera is replaced by a level basis at the same yaw and pitch.
        let b = level_basis(&f, 0.5, 0.2);
        assert!(b[0][2].abs() < 1e-6 && b[2][2] > 0.9);
        assert!((b[1][1].hypot(b[1][0]) - 0.2f32.cos()).abs() < 1e-5);
    }

    #[test]
    fn first_person_anchor_keeps_head_yaw_on_top_of_the_game_camera_yaw() {
        let mut slot = None;
        // First frame: the drawn yaw follows the title camera; pitch comes from the head only.
        let (yaw, pitch) = update_fp_anchor(&mut slot, 1.0, 0.3, 0.2, 0.1, false);
        assert!((yaw - 1.0).abs() < 1e-5 && (pitch - 0.1).abs() < 1e-5, "{yaw} {pitch}");
        // The head turning changes the drawn view 1:1.
        let (yaw, _) = update_fp_anchor(&mut slot, 1.0, 0.3, 0.5, 0.1, false);
        assert!((yaw - 1.3).abs() < 1e-5, "{yaw}");
        // The title camera turning by mouse moves the anchor with it.
        let (yaw, _) = update_fp_anchor(&mut slot, 1.4, 0.3, 0.5, 0.1, false);
        assert!((yaw - 1.7).abs() < 1e-5, "{yaw}");
        // A camera cut (over 1.2 rad) reseeds the anchor on the new title camera yaw.
        let (yaw, _) = update_fp_anchor(&mut slot, -2.0, 0.3, 0.5, 0.1, false);
        assert!((yaw + 2.0).abs() < 1e-5, "{yaw}");
    }

    #[test]
    fn scope_pitch_follows_mouse_and_exit_rebases_the_anchor() {
        let mut slot = None;
        let (yaw, _) = update_fp_anchor(&mut slot, 0.0, 0.0, 0.0, 0.0, false);
        assert!(yaw.abs() < 1e-6);
        // Enter the scope, then title pitch changes (mouse) add to the anchor pitch.
        let _ = update_fp_anchor(&mut slot, 0.0, 0.0, 0.0, 0.0, true);
        let (_, pitch) = update_fp_anchor(&mut slot, 0.0, 0.1, 0.0, 0.0, true);
        assert!((pitch - 0.1).abs() < 1e-5, "{pitch}");
        // Head had turned 0.3 rad while scoped; leaving the scope keeps the drawn yaw and levels pitch.
        update_fp_anchor(&mut slot, 0.0, 0.1, 0.3, 0.0, true);
        let (yaw, pitch) = update_fp_anchor(&mut slot, 0.0, 0.1, 0.3, 0.0, false);
        assert!((yaw - 0.3).abs() < 1e-5 && pitch.abs() < 1e-5, "{yaw} {pitch}");
    }
}
