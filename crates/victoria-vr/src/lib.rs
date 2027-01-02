//! VR for Victoria (`VICKI_VR=1`).
//!
//! True stereo VR on both engines. A dedicated worker thread runs an OpenXR session with a LOCAL
//! reference space and two eye swapchains; each game frame's colour, depth, camera field of view
//! and near/far planes (Classic: copied in `Host::present` from the frame's DLSS/FSR inputs;
//! Native: copied in `Screen::show` from `generate`'s upscaler inputs and the engine picture) are
//! depth-warped into the two eyes by the `vrstereo.hlsl` compute pipeline, and submitted as a
//! projection layer. The headset's head yaw and pitch turn the game camera and the headset's
//! position moves it (Classic `apps/victoria` `vr_cam.rs`; Native `victoria-native-pc`
//! `engine/vr_cam.rs`), so the head has full look-around and 6DoF position while the eye pair is
//! drawn from the frame's depth buffer. Without upscaler inputs the frame is drawn flat into the
//! eyes, still head-tracked. The Native quad path remains for a plain frame copy
//! (`begin_frame_copy`).
//!
//! The depth splat is built once per game frame; the stereo warp runs on every headset frame from
//! that cached splat with the full rotation from the frame camera to the head pose predicted for
//! the display time (`vrstereo.hlsl` `rot`), and the projection layer submits that predicted pose.
//! Head look-around therefore updates at headset refresh even at a low game frame rate, and the
//! runtime's late time-warp only covers the prediction-to-scanout residual.
//!
//! Ported and trimmed from larp-vr's `crates/larp-gpu/src/vr/` and `crates/larp-hle/src/vrcam.rs`
//! (GPL-3.0-or-later, see `docs/credits.md`): [`openxr`] (loader, session, LOCAL/VIEW spaces, eye
//! swapchains, views and projection layer), `stereo.rs` + `vrstereo.hlsl` (depth-based stereo
//! warp), the display worker, 6DoF camera position, and the adaptive camera head filter.
//! With `VICKI_VR` unset or `0`, [`active`] is false and nothing here runs.

pub mod arms;
pub mod openxr;
mod stereo;

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use stereo::{StereoConstants, StereoResources};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT, DXGI_FORMAT_R8G8B8A8_UNORM_SRGB, DXGI_SAMPLE_DESC};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::core::Interface;

/// Whether VR is requested (`VICKI_VR=1`, `true`, `yes`, `on`; off by default).
pub fn active() -> bool {
    static ACTIVE: OnceLock<bool> = OnceLock::new();
    *ACTIVE.get_or_init(|| {
        let on = std::env::var("VICKI_VR").ok().is_some_and(|v| parse_bool(&v));
        if on {
            tracing::info!("vr: VICKI_VR=1 enabled (head-tracked stereo on Classic and Native)");
        }
        on
    })
}

fn parse_bool(value: &str) -> bool {
    matches!(value.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on")
}

const COPY_SLOTS: usize = 8;
const MAX_QUEUED_FRAMES: usize = 4;
/// CAS sharpening of the eye image (`vrstereo.hlsl` `sharp`): offsets the softness of a 1080p source
/// upscaled into the headset's eyes.
const STEREO_SHARPEN: f32 = 0.35;

/// The frame's camera and depth layout, for the stereo warp.
#[derive(Clone, Copy, Debug)]
pub struct FrameMeta {
    /// The vertical field of view of the rendered frame, radians.
    pub vfov_rad: f32,
    pub near: f32,
    pub far: f32,
    pub depth_inverted: bool,
    /// The part of the depth texture the frame uses, pixels.
    pub render: [u32; 2],
    /// True when the source picture is HDR10 PQ (BT.2020), as on a Native HDR screen.
    pub hdr: bool,
}

/// The dimensions and format of the title's depth copy, for the VR ring's own depth texture.
#[derive(Clone, Copy, Debug)]
pub struct DepthCopy {
    pub width: u32,
    pub height: u32,
    pub format: DXGI_FORMAT,
}

struct SharedFrame {
    slot: usize,
    fence_val: u64,
    width: u32,
    height: u32,
    format: DXGI_FORMAT,
    /// True for a stereo projection frame (`begin_frame_stereo`); false for the Native quad.
    stereo: bool,
    /// The ring's depth texture holding this frame's depth copy, when it has one.
    depth: Option<ID3D12Resource>,
    meta: Option<FrameMeta>,
    /// Camera rotation reported by the camera hook for this frame, relative to the start pose.
    cam_q: Quat,
    /// Head orientation relative to the start pose when this frame's camera was made.
    head_q: Quat,
}

struct Mailbox {
    latest: Mutex<VecDeque<SharedFrame>>,
    /// Ring slot the display worker may read now; the game copy skips it.
    active_slot: AtomicU32,
}

struct Ring {
    dst: [Option<ID3D12Resource>; COPY_SLOTS],
    dims: [Option<(u32, u32, i32)>; COPY_SLOTS],
    depth_dst: [Option<ID3D12Resource>; COPY_SLOTS],
    depth_dims: [Option<(u32, u32, i32)>; COPY_SLOTS],
    sent: [u64; COPY_SLOTS],
    next: usize,
    next_fence: u64,
}

struct Runtime {
    device: ID3D12Device,
    copy_fence: ID3D12Fence,
    mailbox: Arc<Mailbox>,
    ring: Mutex<Ring>,
    worker_started: AtomicBool,
}

// SAFETY: D3D12 devices, queues, fences and resources are free-threaded; the ring and mailbox are mutex-guarded.
unsafe impl Send for Runtime {}
unsafe impl Sync for Runtime {}

static RUNTIME: OnceLock<Option<Arc<Runtime>>> = OnceLock::new();

fn runtime(device: &ID3D12Device, vr_queue: &ID3D12CommandQueue) -> Option<Arc<Runtime>> {
    RUNTIME
        .get_or_init(|| {
            if !active() {
                return None;
            }
            let copy_fence: ID3D12Fence = match unsafe { device.CreateFence(0, D3D12_FENCE_FLAG_NONE) } {
                Ok(f) => f,
                Err(e) => {
                    tracing::warn!(error = %e, "vr: copy fence creation failed");
                    return None;
                }
            };
            let rt = Arc::new(Runtime {
                device: device.clone(),
                copy_fence,
                mailbox: Arc::new(Mailbox {
                    latest: Mutex::new(VecDeque::with_capacity(MAX_QUEUED_FRAMES)),
                    active_slot: AtomicU32::new(u32::MAX),
                }),
                ring: Mutex::new(Ring {
                    dst: std::array::from_fn(|_| None),
                    dims: [None; COPY_SLOTS],
                    depth_dst: std::array::from_fn(|_| None),
                    depth_dims: [None; COPY_SLOTS],
                    sent: [0; COPY_SLOTS],
                    next: 0,
                    next_fence: 0,
                }),
                worker_started: AtomicBool::new(false),
            });
            if !rt.worker_started.swap(true, Ordering::AcqRel) {
                let worker = Arc::clone(&rt);
                let queue = vr_queue.clone();
                let started = std::thread::Builder::new()
                    .name("victoria-vr".into())
                    .spawn(move || worker_thread(worker, queue));
                if let Err(e) = started {
                    tracing::warn!(error = %e, "vr: display worker spawn failed");
                    return None;
                }
            }
            Some(rt)
        })
        .clone()
}

/// Creates the copy ring and starts the display worker on a dedicated D3D12 queue. Idempotent.
pub fn start(device: &ID3D12Device, vr_queue: &ID3D12CommandQueue) {
    if active() {
        let _ = runtime(device, vr_queue);
    }
}

fn create_texture(device: &ID3D12Device, width: u32, height: u32, format: DXGI_FORMAT) -> Result<ID3D12Resource, String> {
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: width as u64,
        Height: height,
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Alignment: 0,
        Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN,
        Flags: D3D12_RESOURCE_FLAG_NONE,
    };
    let mut out: Option<ID3D12Resource> = None;
    unsafe {
        device
            .CreateCommittedResource(
                &heap,
                D3D12_HEAP_FLAG_NONE,
                &desc,
                D3D12_RESOURCE_STATE_COMMON,
                None,
                &mut out,
            )
            .map_err(|e| format!("{e}"))?;
    }
    out.ok_or_else(|| "CreateCommittedResource returned no resource".to_string())
}

/// One game-frame copy into the VR ring. Record the copies into the engine's command list, execute
/// that list, signal [`CopySlot::fence`] at [`CopySlot::fence_value`] on the same queue, then call
/// [`CopySlot::commit`]. Dropping without `commit` releases the slot without showing the frame.
pub struct CopySlot {
    rt: Arc<Runtime>,
    slot: usize,
    dst: ID3D12Resource,
    depth_dst: Option<ID3D12Resource>,
    fence_val: u64,
    width: u32,
    height: u32,
    format: DXGI_FORMAT,
    stereo: bool,
    meta: Option<FrameMeta>,
    cam_q: Quat,
    head_q: Quat,
    committed: bool,
}

impl CopySlot {
    pub fn destination(&self) -> &ID3D12Resource {
        &self.dst
    }

    /// The ring's depth texture for this slot, when [`begin_frame_stereo`] was given a depth copy.
    pub fn depth_destination(&self) -> Option<&ID3D12Resource> {
        self.depth_dst.as_ref()
    }

    pub fn fence(&self) -> &ID3D12Fence {
        &self.rt.copy_fence
    }

    pub fn fence_value(&self) -> u64 {
        self.fence_val
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn format(&self) -> DXGI_FORMAT {
        self.format
    }

    /// Publishes the frame to the display worker. Call after the queue signalled `fence_value`.
    pub fn commit(mut self) {
        self.committed = true;
    }
}

impl Drop for CopySlot {
    fn drop(&mut self) {
        if !self.committed {
            return;
        }
        {
            let mut ring = self.rt.ring.lock().unwrap_or_else(|e| e.into_inner());
            ring.sent[self.slot] = self.fence_val;
        }
        let mut latest = self.rt.mailbox.latest.lock().unwrap_or_else(|e| e.into_inner());
        latest.push_back(SharedFrame {
            slot: self.slot,
            fence_val: self.fence_val,
            width: self.width,
            height: self.height,
            format: self.format,
            stereo: self.stereo,
            depth: self.depth_dst.clone(),
            meta: self.meta,
            cam_q: self.cam_q,
            head_q: self.head_q,
        });
        while latest.len() > MAX_QUEUED_FRAMES {
            latest.pop_front();
        }
    }
}

fn begin(
    device: &ID3D12Device,
    width: u32,
    height: u32,
    format: DXGI_FORMAT,
    stereo: bool,
    depth: Option<DepthCopy>,
    meta: Option<FrameMeta>,
    pose: Option<(Quat, Quat)>,
) -> Option<CopySlot> {
    if !active() || width == 0 || height == 0 {
        return None;
    }
    let rt = RUNTIME.get().and_then(|r| r.as_ref())?.clone();
    let mut ring = rt.ring.lock().unwrap_or_else(|e| e.into_inner());
    let completed = unsafe { rt.copy_fence.GetCompletedValue() };
    let active = rt.mailbox.active_slot.load(Ordering::Acquire) as usize;
    let mut chosen = None;
    for step in 0..COPY_SLOTS {
        let cand = (ring.next + step) % COPY_SLOTS;
        if cand != active && ring.sent[cand] <= completed {
            chosen = Some(cand);
            break;
        }
    }
    let slot = chosen?;
    ring.next = (slot + 1) % COPY_SLOTS;
    let dims = (width, height, format.0);
    if ring.dims[slot] != Some(dims) || ring.dst[slot].is_none() {
        match create_texture(device, width, height, format) {
            Ok(tex) => {
                ring.dst[slot] = Some(tex);
                ring.dims[slot] = Some(dims);
            }
            Err(e) => {
                tracing::warn!(error = %e, "vr: ring texture allocation failed");
                return None;
            }
        }
    }
    let mut depth_dst = None;
    if let Some(d) = depth.filter(|d| d.width > 0 && d.height > 0) {
        let ddims = (d.width, d.height, d.format.0);
        if ring.depth_dims[slot] != Some(ddims) || ring.depth_dst[slot].is_none() {
            match create_texture(device, d.width, d.height, d.format) {
                Ok(tex) => {
                    ring.depth_dst[slot] = Some(tex);
                    ring.depth_dims[slot] = Some(ddims);
                }
                Err(e) => {
                    tracing::warn!(error = %e, "vr: ring depth texture allocation failed");
                    return None;
                }
            }
        }
        depth_dst = ring.depth_dst[slot].clone();
    }
    ring.next_fence += 1;
    let fence_val = ring.next_fence;
    let dst = ring.dst[slot].clone()?;
    let (cam_q, head_q) = pose.unwrap_or((Quat::IDENTITY, Quat::IDENTITY));
    Some(CopySlot {
        rt: Arc::clone(&rt),
        slot,
        dst,
        depth_dst,
        fence_val,
        width,
        height,
        format,
        stereo,
        meta,
        cam_q,
        head_q,
        committed: false,
    })
}

/// Reserves a ring slot for a plain frame copy (stage 1 quad fallback; Native now uses
/// [`begin_frame_stereo`]). `None` when VR is off, no slot is free, or allocation failed. Call
/// [`start`] first with the dedicated display queue.
pub fn begin_frame_copy(
    device: &ID3D12Device,
    width: u32,
    height: u32,
    format: DXGI_FORMAT,
) -> Option<CopySlot> {
    begin(device, width, height, format, false, None, None, None)
}

/// Reserves a ring slot for a stereo frame: colour, optional depth copy (the ring's depth texture
/// is at `depth_destination`) and the camera/depth layout `meta`. `None` when VR is off, no slot
/// is free, or allocation failed.
pub fn begin_frame_stereo(
    device: &ID3D12Device,
    width: u32,
    height: u32,
    format: DXGI_FORMAT,
    depth: Option<DepthCopy>,
    meta: FrameMeta,
) -> Option<CopySlot> {
    let (cam_q, head_q) = {
        let pose = CAMERA_POSE.lock().unwrap_or_else(|e| e.into_inner());
        (pose.cam_q, pose.head_q)
    };
    begin(device, width, height, format, true, depth, Some(meta), Some((cam_q, head_q)))
}

// ---------------------------------------------------------------------------
// Head tracking: the display worker publishes the relative head pose, position and
// the headset's field of view; the camera hook reads them, moves the camera, and
// reports the pose it applied for the stereo warp and the OpenXR render pose.
// ---------------------------------------------------------------------------

static HEAD_ACTIVE: AtomicBool = AtomicBool::new(false);
static HEAD_YAW: AtomicU32 = AtomicU32::new(0);
static HEAD_PITCH: AtomicU32 = AtomicU32::new(0);
static HEAD_ROLL: AtomicU32 = AtomicU32::new(0);
/// Headset position offset in the camera's yaw frame (metres): right, up, back.
static HEAD_OFFSET: [AtomicU32; 3] = [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)];
static CAM_FOV: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Copy)]
struct CameraPose {
    cam_q: Quat,
    head_q: Quat,
}

/// The camera pose reported by the engine camera hook for the frame being presented.
static CAMERA_POSE: Mutex<CameraPose> = Mutex::new(CameraPose {
    cam_q: Quat::IDENTITY,
    head_q: Quat::IDENTITY,
});

/// Whether the display worker has seen a tracked head pose yet.
pub fn head_active() -> bool {
    HEAD_ACTIVE.load(Ordering::Acquire)
}

/// Head yaw in radians relative to the pose at VR start (`> 0` looks left).
pub fn head_yaw() -> f32 {
    f32::from_bits(HEAD_YAW.load(Ordering::Relaxed))
}

/// Head pitch in radians relative to the pose at VR start (`> 0` looks up).
pub fn head_pitch() -> f32 {
    f32::from_bits(HEAD_PITCH.load(Ordering::Relaxed))
}

/// Head roll in radians relative to the pose at VR start (`> 0` tilts left).
pub fn head_roll() -> f32 {
    f32::from_bits(HEAD_ROLL.load(Ordering::Relaxed))
}

/// Headset position offset in the camera's yaw frame (metres): `[right, up, back]`.
/// Zero until the runtime reports a valid position.
pub fn head_offset() -> [f32; 3] {
    std::array::from_fn(|i| f32::from_bits(HEAD_OFFSET[i].load(Ordering::Relaxed)))
}

// ---------------------------------------------------------------------------
// Controllers: the display worker polls the OpenXR action set each tick and
// publishes the controller state plus both hand grip poses relative to the head,
// in the unrolled camera basis (+X right, +Y up, -Z ahead). The arm IK reads them
// through `arms::vr`.
// ---------------------------------------------------------------------------

/// One controller's grip pose relative to the head, in the head's yaw/pitch frame (`[right, up,
/// back]` metres), and the hand's forward and up vectors there.
#[derive(Clone, Copy, Debug)]
pub struct GripSample {
    pub offset: [f32; 3],
    pub forward: [f32; 3],
    pub up: [f32; 3],
}

static CONTROLLER: Mutex<Option<openxr::VrControllerState>> = Mutex::new(None);
static IK_POSES: Mutex<Option<(std::time::Instant, [Option<GripSample>; 2])>> = Mutex::new(None);

/// The latest polled controller state (sticks, triggers, grips, buttons; inactive when the
/// runtime reports no controller activity).
pub fn controller_state() -> openxr::VrControllerState {
    CONTROLLER.lock().unwrap_or_else(|e| e.into_inner()).unwrap_or_default()
}

fn set_controller_state(cs: openxr::VrControllerState) {
    *CONTROLLER.lock().unwrap_or_else(|e| e.into_inner()) = Some(cs);
}

/// The current hand grip poses, or `None` when stale (over 100 ms old) or neither hand is tracked.
pub fn grip_samples() -> Option<[Option<GripSample>; 2]> {
    let (when, hands) = (*IK_POSES.lock().unwrap_or_else(|e| e.into_inner()))?;
    (when.elapsed() < std::time::Duration::from_millis(100) && hands.iter().any(Option::is_some)).then_some(hands)
}

/// The wrist tilt of each hand (pitch -15 degrees; the right hand also gets 10 degrees of yaw so
/// a weapon barrel and sight line up with the controller's aim axis), as larp-vr's `wrist_tilt`.
fn wrist_tilt(side: usize) -> Quat {
    let qp = q_from_pitch((-15.0_f32).to_radians());
    if side == 1 {
        q_mul(q_from_yaw((-10.0_f32).to_radians()), qp).norm()
    } else {
        qp
    }
}

/// Turns the two hand poses of one display tick into head-relative [`GripSample`]s and publishes
/// them (larp-vr's `update_grips`). `center` and `head` are the raw head position and orientation
/// in the LOCAL space the controller poses are in; `live` is false when the head or controllers
/// are not tracked, in a vehicle, or under a cinematic camera, which clears the poses.
fn update_grips(cs: &openxr::VrControllerState, center: [f32; 3], head: Quat, live: bool) {
    let active = live
        && arms::vr::larp_arms()
        && !arms::vr::in_vehicle()
        && !arms::vr::cinematic_camera_active();
    let head = head.norm();
    let inv = q_mul(head, q_from_z_roll(-quat_to_ypr(head).2)).norm().conj();
    let hands = [0usize, 1].map(|side| {
        let pose = cs.grips[side]?;
        let p = pose.position;
        let offset = q_rotate(inv, [p.x - center[0], p.y - center[1], p.z - center[2]]);
        let distance: f32 = offset.iter().map(|x| x * x).sum();
        if !(0.0001..2.56).contains(&distance) {
            return None;
        }
        let q = q_mul(q_mul(inv, Quat::from(pose.orientation).norm()), wrist_tilt(side)).norm();
        Some(GripSample {
            offset,
            forward: q_rotate(q, [0.0, 0.0, -1.0]),
            up: q_rotate(q, [0.0, 1.0, 0.0]),
        })
    });
    *IK_POSES.lock().unwrap_or_else(|e| e.into_inner()) =
        active.then_some((std::time::Instant::now(), hands));
}

/// Vertical field of view in degrees for the game camera, from the headset's own eye FOVs.
pub fn cam_fov_deg() -> f32 {
    let bits = CAM_FOV.load(Ordering::Relaxed);
    if bits == 0 { 95.0 } else { f32::from_bits(bits) }
}

/// Records the head yaw, pitch and roll the Classic/Native camera hook applied to this frame's
/// camera. `begin_frame_stereo` snapshots it with the frame; the stereo warp maps rays from the
/// head pose predicted for each display frame into this frame's camera (`cam_q`), and submits that
/// predicted view pose, so head motion after the frame is reprojected on every display frame.
pub fn note_camera_pose(yaw: f32, pitch: f32, roll: f32) {
    if !yaw.is_finite() || !pitch.is_finite() || !roll.is_finite() {
        return;
    }
    let cam_q = q_mul(q_from_yaw(yaw), q_from_pitch(pitch)).norm();
    let head_q = q_mul(cam_q, q_from_z_roll(roll)).norm();
    let mut pose = CAMERA_POSE.lock().unwrap_or_else(|e| e.into_inner());
    *pose = CameraPose { cam_q, head_q };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Quat {
    const IDENTITY: Self = Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };

    fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite() && self.w.is_finite()
    }

    fn norm(self) -> Self {
        let l = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        if l < 1e-6 || !l.is_finite() {
            Self::IDENTITY
        } else {
            Self { x: self.x / l, y: self.y / l, z: self.z / l, w: self.w / l }
        }
    }

    fn conj(self) -> Self {
        Self { x: -self.x, y: -self.y, z: -self.z, w: self.w }
    }
}

impl From<openxr::XrQuaternionf> for Quat {
    fn from(q: openxr::XrQuaternionf) -> Self {
        Self { x: q.x, y: q.y, z: q.z, w: q.w }
    }
}

fn q_mul(a: Quat, b: Quat) -> Quat {
    Quat {
        x: a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y,
        y: a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x,
        z: a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w,
        w: a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
    }
}

fn q_from_yaw(a: f32) -> Quat {
    let h = a * 0.5;
    Quat { x: 0.0, y: h.sin(), z: 0.0, w: h.cos() }
}

fn q_from_pitch(a: f32) -> Quat {
    let h = a * 0.5;
    Quat { x: h.sin(), y: 0.0, z: 0.0, w: h.cos() }
}

pub(crate) fn q_from_z_roll(a: f32) -> Quat {
    let h = a * 0.5;
    Quat { x: 0.0, y: 0.0, z: h.sin(), w: h.cos() }
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn q_rotate(q: Quat, v: [f32; 3]) -> [f32; 3] {
    let q = q.norm();
    let u = [q.x, q.y, q.z];
    let t = cross(u, v).map(|t| t * 2.0);
    let c = cross(u, t);
    [v[0] + q.w * t[0] + c[0], v[1] + q.w * t[1] + c[1], v[2] + q.w * t[2] + c[2]]
}

/// Normalized linear blend of two rotations along the shortest arc.
fn nlerp_pose(a: Quat, b: Quat, t: f32) -> Quat {
    let dot = a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w;
    let sign = if dot < 0.0 { -1.0 } else { 1.0 };
    Quat {
        x: a.x + (b.x * sign - a.x) * t,
        y: a.y + (b.y * sign - a.y) * t,
        z: a.z + (b.z * sign - a.z) * t,
        w: a.w + (b.w * sign - a.w) * t,
    }
    .norm()
}

/// Rotation matrix in the layout of `vrstereo.hlsl`'s `rot` (row-major 3x3).
pub(crate) fn q_to_mat3(q: Quat) -> [f32; 9] {
    let q = q.norm();
    let (x, y, z, w) = (q.x, q.y, q.z, q.w);
    let (xx, yy, zz) = (x * x, y * y, z * z);
    let (xy, xz, yz) = (x * y, x * z, y * z);
    let (wx, wy, wz) = (w * x, w * y, w * z);
    [
        1.0 - 2.0 * (yy + zz), 2.0 * (xy - wz), 2.0 * (xz + wy),
        2.0 * (xy + wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz - wx),
        2.0 * (xz - wy), 2.0 * (yz + wx), 1.0 - 2.0 * (xx + yy),
    ]
}

/// Extracts `(yaw, pitch, roll)` radians from an OpenXR orientation quaternion (`yaw > 0` left,
/// `pitch > 0` up, `roll > 0` tilting left), as larp-vr's `quat_to_ypr`.
pub(crate) fn quat_to_ypr(q: Quat) -> (f32, f32, f32) {
    let m = q_to_mat3(q);
    let fx = -m[2];
    let fy = -m[5];
    let fz = -m[8];
    let yaw = (-fx).atan2(-fz);
    let pitch = fy.clamp(-1.0, 1.0).asin();
    let roll = m[3].atan2(m[4]);
    (yaw, pitch, roll)
}

// ---------------------------------------------------------------------------
// Display worker
// ---------------------------------------------------------------------------

fn barrier(resource: &ID3D12Resource, before: D3D12_RESOURCE_STATES, after: D3D12_RESOURCE_STATES) -> D3D12_RESOURCE_BARRIER {
    D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                // SAFETY: a borrowed pointer; the barrier never releases it.
                pResource: unsafe { std::mem::transmute_copy(resource) },
                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                StateBefore: before,
                StateAfter: after,
            }),
        },
    }
}

/// Head pose state owned by the display worker: start reference, 6DoF dead-zone hold position,
/// and the smoothed camera head rotation (larp-vr's adaptive micro-jitter filter).
#[derive(Default)]
struct HeadTracking {
    reference: Option<Quat>,
    ref_pos: Option<[f32; 3]>,
    hold_pos: [f32; 3],
    cam_filter: Option<(Quat, f32)>,
}

const SIX_DOF_DEAD_M: f32 = 0.01;
const SIX_DOF_LIMIT_M: f32 = 1.25;

/// Moves `hold` toward `pos`, leaving a `dead` radius around the last position so small head
/// tremor does not shake the camera.
fn hold_zone(hold: &mut [f32; 3], pos: [f32; 3], dead: f32) {
    let d = [pos[0] - hold[0], pos[1] - hold[1], pos[2] - hold[2]];
    let dist = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if dist.is_finite() && dist > dead {
        let s = (dist - dead) / dist;
        for i in 0..3 {
            hold[i] += d[i] * s;
        }
    }
}

/// Converts a LOCAL-space displacement to the camera's yaw frame `[right, up, back]`.
fn room_offset(abs_head: Quat, delta: [f32; 3]) -> [f32; 3] {
    let (yaw, _, _) = quat_to_ypr(abs_head);
    q_rotate(q_from_yaw(yaw).conj(), delta)
}

/// Smooths sub-0.05 degree head micro-tremor on the orientation driving the game camera, as
/// larp-vr does; fast turns open the filter (`alpha` goes to 1). The raw head pose still drives
/// the OpenXR render pose's late time-warp.
fn smooth_cam_head(prev: Option<(Quat, f32)>, raw: Quat, now_ms: f32) -> Quat {
    let Some((last, last_ms)) = prev else { return raw };
    let dt = ((now_ms - last_ms) * 0.001).clamp(0.002, 0.1);
    let dot = (last.x * raw.x + last.y * raw.y + last.z * raw.z + last.w * raw.w).abs().min(1.0);
    let ang = 2.0 * dot.acos();
    if ang > 0.35 {
        return raw;
    }
    let cutoff = 3.5 + 45.0 * (ang / dt);
    let tau = 1.0 / (std::f32::consts::TAU * cutoff);
    let alpha = (dt / (dt + tau)).clamp(0.12, 1.0);
    nlerp_pose(last, raw, alpha)
}

fn zero_head_offset(head: &mut HeadTracking) {
    head.ref_pos = None;
    for a in &HEAD_OFFSET {
        a.store(0.0f32.to_bits(), Ordering::Relaxed);
    }
}

/// Publishes the head pose, 6DoF offset and camera FOV from the views; returns the filtered head
/// orientation relative to the start pose.
fn publish_head(
    views: &[openxr::XrView; 2],
    orientation_valid: bool,
    position_valid: bool,
    now_ms: f32,
    head: &mut HeadTracking,
) -> Quat {
    if !orientation_valid {
        zero_head_offset(head);
        return head.cam_filter.map_or(Quat::IDENTITY, |(q, _)| q);
    }
    let abs = Quat::from(views[0].pose.orientation).norm();
    if !abs.is_finite() {
        zero_head_offset(head);
        return head.cam_filter.map_or(Quat::IDENTITY, |(q, _)| q);
    }
    let reference = *head.reference.get_or_insert(abs);
    let raw = q_mul(reference.conj(), abs).norm();
    let rel = smooth_cam_head(head.cam_filter, raw, now_ms);
    head.cam_filter = Some((rel, now_ms));
    let (yaw, pitch, roll) = quat_to_ypr(rel);
    HEAD_YAW.store(yaw.to_bits(), Ordering::Relaxed);
    HEAD_PITCH.store(pitch.to_bits(), Ordering::Relaxed);
    HEAD_ROLL.store(roll.to_bits(), Ordering::Relaxed);
    HEAD_ACTIVE.store(true, Ordering::Release);

    if position_valid {
        let (a, b) = (views[0].pose.position, views[1].pose.position);
        let pos = [(a.x + b.x) * 0.5, (a.y + b.y) * 0.5, (a.z + b.z) * 0.5];
        if pos.iter().all(|v| v.is_finite()) {
            if head.ref_pos.is_none() {
                head.ref_pos = Some(pos);
                head.hold_pos = pos;
            }
            let mut hold = head.hold_pos;
            hold_zone(&mut hold, pos, SIX_DOF_DEAD_M);
            head.hold_pos = hold;
            let start = head.ref_pos.unwrap_or(pos);
            let delta = [hold[0] - start[0], hold[1] - start[1], hold[2] - start[2]];
            let abs_cam = q_mul(reference, rel).norm();
            let local = room_offset(abs_cam, delta);
            for i in 0..3 {
                let v = local[i].clamp(-SIX_DOF_LIMIT_M, SIX_DOF_LIMIT_M);
                HEAD_OFFSET[i].store(v.to_bits(), Ordering::Relaxed);
            }
        } else {
            zero_head_offset(head);
        }
    } else {
        zero_head_offset(head);
    }

    let mut need = 0.0f32;
    for v in views {
        need = need.max(v.fov.angleUp.tan().abs()).max(v.fov.angleDown.tan().abs());
    }
    if need.is_finite() && need > 0.05 && need < 10.0 {
        // A little margin over the headset's vertical half-FOV so the window covers the eyes.
        let deg = (2.0 * (need * 1.03).atan()).to_degrees().clamp(70.0, 110.0);
        CAM_FOV.store(deg.to_bits(), Ordering::Relaxed);
    }
    rel
}

fn eye_tangents(f: openxr::XrFovf) -> [f32; 4] {
    [-f.angleLeft.tan(), f.angleRight.tan(), f.angleUp.tan(), -f.angleDown.tan()]
}

/// Head orientation at the display frame's predicted time, relative to the start pose; `None`
/// when the runtime gave no valid orientation or reference.
fn live_head_rel(
    reference: Option<Quat>,
    orientation_valid: bool,
    views: &[openxr::XrView; 2],
) -> Option<Quat> {
    if !orientation_valid {
        return None;
    }
    let reference = reference?;
    let abs = Quat::from(views[0].pose.orientation);
    abs.is_finite().then(|| q_mul(reference.conj(), abs.norm()).norm())
}

/// The warp's constants for one game frame, the live predicted head pose and the headset's views.
fn stereo_constants(
    cur: &SharedFrame,
    eye_w: u32,
    eye_h: u32,
    eye_format: DXGI_FORMAT,
    views: &[openxr::XrView; 2],
    live_q: Option<Quat>,
    meta: &FrameMeta,
    depth_present: bool,
) -> StereoConstants {
    let l = eye_tangents(views[0].fov);
    let r = eye_tangents(views[1].fov);
    let vfov = if meta.vfov_rad.is_finite() && meta.vfov_rad > 0.05 && meta.vfov_rad < 3.1 {
        meta.vfov_rad
    } else {
        95f32.to_radians()
    };
    let th = (vfov * 0.5).tan();
    let tw = th * (cur.width as f32 / cur.height.max(1) as f32);
    let a = views[0].pose.position;
    let b = views[1].pose.position;
    let ipd = ((b.x - a.x).powi(2) + (b.y - a.y).powi(2) + (b.z - a.z).powi(2)).sqrt();
    let ipd = if ipd.is_finite() && (0.01..0.15).contains(&ipd) { ipd } else { 0.063 };
    let k = (eye_w as f32 * 0.5) / tw * ipd;
    let cap = 192.0 * (eye_w as f32 / 1920.0);
    // Full rotation from the live predicted head frame to the frame camera's window: the game
    // frame carries the head yaw/pitch/roll the camera hook applied at frame time, and the warp
    // turns every display-frame ray by the difference to the head pose predicted for this display
    // frame. Without a live pose the frame's own head pose gives the roll baked into the pair.
    let head_now = live_q.filter(|q| q.is_finite()).unwrap_or(cur.head_q);
    let delta = q_mul(cur.cam_q.conj(), head_now).norm();
    let rot = q_to_mat3(delta);
    let (_, _, roll_rad) = quat_to_ypr(delta);
    let mut flags = stereo::F_HOLE_MIRROR | stereo::F_CATMULL_ROM | stereo::F_EDGE_GUIDE;
    if meta.depth_inverted {
        flags |= stereo::F_DEPTH_INVERTED;
    }
    if !depth_present || k <= 0.0 {
        flags |= stereo::F_FLAT;
    }
    if meta.hdr {
        flags |= stereo::F_HDR;
    }
    if eye_format != DXGI_FORMAT_R8G8B8A8_UNORM_SRGB {
        flags |= stereo::F_OUT_LINEAR;
    }
    let rw = meta.render[0].max(1);
    let rh = meta.render[1].max(1);
    StereoConstants {
        src_w: cur.width,
        src_h: cur.height,
        rw,
        rh,
        eye_w,
        eye_h,
        sx: cur.width as f32 / rw as f32,
        sy: cur.height as f32 / rh as f32,
        near_z: meta.near.max(0.001),
        k,
        cap,
        tw,
        th,
        out_l: l[0],
        in_l: l[1],
        top_l: l[2],
        bot_l: l[3],
        in_r: r[0],
        out_r: r[1],
        top_r: r[2],
        bot_r: r[3],
        rot,
        sharp: STEREO_SHARPEN,
        white_nits: 250.0,
        gamma_lift: 1.0,
        edge_fade: 0.0,
        roll_rad,
        reticle_tx: 0.0,
        flags,
        tag_hi: 0,
        far_z: meta.far.max(1.0),
        conv_px: 0.0,
        asw_l: [0.0; 3],
        asw_stale_eye: 0,
        asw_r: [0.0; 3],
        asw_qr: [0.0, 0.0, 0.0, 1.0],
        reticle_ty: 0.0,
        clamp_tw: tw,
        clamp_th: th,
        ui_scale: 1.0,
        aim_shift: 0.0,
        hand_r: [0; 3],
        hand_l: [0; 2],
        eye_half: 0.5 * ipd,
        afw_baseline: 0.0,
    }
}

fn worker_thread(rt: Arc<Runtime>, vr_queue: ID3D12CommandQueue) {
    tracing::info!("vr: starting dedicated OpenXR display worker");
    let mut xr = match openxr::OpenXrSession::new(&rt.device, &vr_queue) {
        Ok(s) => s,
        Err(e) => {
            tracing::warn!(error = %e, "vr: OpenXR init failed; continuing in flat mode");
            return;
        }
    };
    let worker_objects = (|| -> Result<(ID3D12CommandAllocator, ID3D12GraphicsCommandList, ID3D12Fence), String> {
        // SAFETY: plain D3D12 creations on the live device.
        unsafe {
            let allocator: ID3D12CommandAllocator =
                rt.device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).map_err(|e| format!("{e}"))?;
            let list: ID3D12GraphicsCommandList =
                rt.device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None).map_err(|e| format!("{e}"))?;
            let _ = list.Close();
            let fence: ID3D12Fence = rt.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).map_err(|e| format!("{e}"))?;
            Ok((allocator, list, fence))
        }
    })();
    let (allocator, list, fence) = match worker_objects {
        Ok(o) => o,
        Err(e) => {
            tracing::warn!(error = %e, "vr: worker D3D12 objects failed");
            return;
        }
    };
    let eye_w = xr.eye_width();
    let eye_h = xr.eye_height();
    let eye_format = xr.eye_format();
    let mut stereo: Option<StereoResources> = None;
    let mut head = HeadTracking::default();
    let started = std::time::Instant::now();
    let mut fence_val = 0u64;
    let mut current: Option<SharedFrame> = None;
    let mut logged_quad_error = false;
    let mut logged_stereo_error = false;
    let fence_event = match unsafe { CreateEventW(None, false, false, None) } {
        Ok(e) => e,
        Err(e) => {
            tracing::warn!(error = %e, "vr: display fence event creation failed");
            return;
        }
    };
    loop {
        if xr.exit_requested {
            tracing::info!("vr: OpenXR exit requested; stopping display worker");
            break;
        }
        let frame = match xr.begin_frame() {
            Ok(Some(f)) => f,
            Ok(None) => {
                std::thread::sleep(std::time::Duration::from_millis(2));
                continue;
            }
            Err(e) => {
                tracing::warn!(error = %e, "vr: OpenXR begin_frame failed");
                std::thread::sleep(std::time::Duration::from_millis(50));
                continue;
            }
        };
        // Previous display work must finish before its list is reset, its textures are resized, or a
        // source ring slot is reused. Wait on a real event, not a null one.
        if fence_val > 0 {
            unsafe {
                if fence.GetCompletedValue() < fence_val {
                    let _ = fence.SetEventOnCompletion(fence_val, fence_event);
                    let _ = WaitForSingleObject(fence_event, 2000);
                }
            }
        }
        let now_ms = started.elapsed().as_secs_f32() * 1000.0;
        let _ = publish_head(&frame.views, frame.orientation_valid, frame.position_valid, now_ms, &mut head);
        let live_q = live_head_rel(head.reference, frame.orientation_valid, &frame.views);
        // Controllers and hand poses from the same frame tick as the head.
        let cs = xr.poll_controllers(frame.predicted_display_time);
        set_controller_state(cs);
        let (pa, pb) = (frame.views[0].pose.position, frame.views[1].pose.position);
        let center = [(pa.x + pb.x) * 0.5, (pa.y + pb.y) * 0.5, (pa.z + pb.z) * 0.5];
        let raw_head = Quat::from(frame.views[0].pose.orientation).norm();
        let grips_live = head_active() && frame.position_valid && frame.orientation_valid && cs.active;
        update_grips(&cs, center, raw_head, grips_live);
        let completed = unsafe { rt.copy_fence.GetCompletedValue() };
        let mut latest = rt.mailbox.latest.lock().unwrap_or_else(|e| e.into_inner());
        let mut chosen = None;
        while let Some(front) = latest.front() {
            if front.fence_val <= completed {
                chosen = latest.pop_front();
            } else {
                break;
            }
        }
        drop(latest);
        if let Some(f) = chosen {
            rt.mailbox.active_slot.store(f.slot as u32, Ordering::Release);
            current = Some(f);
        }
        let Some(cur) = current.as_ref() else {
            xr.end_frame_empty(&frame);
            std::thread::sleep(std::time::Duration::from_millis(2));
            continue;
        };
        let src = {
            let ring = rt.ring.lock().unwrap_or_else(|e| e.into_inner());
            ring.dst[cur.slot].clone()
        };
        let Some(src) = src else {
            xr.end_frame_empty(&frame);
            continue;
        };
        if cur.stereo {
            let meta = cur.meta.unwrap_or(FrameMeta {
                vfov_rad: 95f32.to_radians(),
                near: 0.05,
                far: 10000.0,
                depth_inverted: true,
                render: [cur.width, cur.height],
                hdr: false,
            });
            let rw = meta.render[0].max(1);
            let rh = meta.render[1].max(1);
            if stereo.as_ref().is_none_or(|s| s.rw != rw || s.rh != rh || s.eye_w != eye_w || s.eye_h != eye_h) {
                match StereoResources::new(&rt.device, eye_w, eye_h, rw, rh, eye_format) {
                    Ok(s) => stereo = Some(s),
                    Err(e) => {
                        if !logged_stereo_error {
                            logged_stereo_error = true;
                            tracing::warn!(error = %e, "vr: stereo resources failed");
                        }
                        xr.end_frame_empty(&frame);
                        continue;
                    }
                }
            }
            let eyes = match xr.acquire_eye_images() {
                Ok(e) => e,
                Err(e) => {
                    if !logged_stereo_error {
                        logged_stereo_error = true;
                        tracing::warn!(error = %e, "vr: eye swapchain images unavailable");
                    }
                    xr.end_frame_empty(&frame);
                    std::thread::sleep(std::time::Duration::from_millis(10));
                    continue;
                }
            };
            let depth_src = cur.depth.clone();
            let constants = stereo_constants(cur, eye_w, eye_h, eye_format, &frame.views, live_q, &meta, depth_src.is_some());
            let recorded: Result<(), String> = (|| unsafe {
                allocator.Reset().map_err(|e| format!("{e}"))?;
                list.Reset(&allocator, None).map_err(|e| format!("{e}"))?;
                list.ResourceBarrier(&[barrier(&src, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE)]);
                if let Some(d) = depth_src.as_ref() {
                    list.ResourceBarrier(&[barrier(d, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE)]);
                }
                let s = stereo.as_mut().ok_or_else(|| "stereo resources missing".to_string())?;
                s.record(&rt.device, &list, &src, depth_src.as_ref(), [&eyes[0], &eyes[1]], constants, cur.fence_val, cur.fence_val)?;
                list.ResourceBarrier(&[barrier(&src, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_COMMON)]);
                if let Some(d) = depth_src.as_ref() {
                    list.ResourceBarrier(&[barrier(d, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_COMMON)]);
                }
                list.Close().map_err(|e| format!("{e}"))?;
                vr_queue.Wait(&rt.copy_fence, cur.fence_val).map_err(|e| format!("{e}"))?;
                let command_list: ID3D12CommandList = list.cast().map_err(|e| format!("{e}"))?;
                vr_queue.ExecuteCommandLists(&[Some(command_list)]);
                fence_val += 1;
                vr_queue.Signal(&fence, fence_val).map_err(|e| format!("{e}"))?;
                Ok(())
            })();
            match recorded {
                Ok(()) => {
                    // The warp drew the eyes from the live predicted head pose relative to the frame
                    // camera, so the eye images already match the predicted view; submit it. The
                    // runtime's late time-warp now only covers the prediction-to-scanout residual.
                    let poses = [frame.views[0].pose, frame.views[1].pose];
                    let fovs = [frame.views[0].fov, frame.views[1].fov];
                    if let Err(e) = xr.end_frame_projection(&frame, poses, fovs) {
                        if !logged_stereo_error {
                            logged_stereo_error = true;
                            tracing::warn!(error = %e, "vr: projection end_frame failed");
                        }
                    }
                }
                Err(e) => {
                    unsafe { let _ = list.Close(); }
                    xr.end_frame_empty(&frame);
                    if !logged_stereo_error {
                        logged_stereo_error = true;
                        tracing::warn!(error = %e, "vr: stereo warp failed");
                    }
                }
            }
            continue;
        }
        // Native: the stage 1 head-locked virtual-screen quad.
        let quad = match xr.acquire_quad_image(cur.width, cur.height, cur.format) {
            Ok(q) => q,
            Err(e) => {
                if !logged_quad_error {
                    logged_quad_error = true;
                    tracing::warn!(error = %e, "vr: virtual screen quad unavailable");
                }
                xr.end_frame_empty(&frame);
                std::thread::sleep(std::time::Duration::from_millis(10));
                continue;
            }
        };
        let recorded: Result<(), String> = (|| unsafe {
            allocator.Reset().map_err(|e| format!("{e}"))?;
            list.Reset(&allocator, None).map_err(|e| format!("{e}"))?;
            list.ResourceBarrier(&[
                barrier(&src, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_STATE_COPY_SOURCE),
                barrier(&quad, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_STATE_COPY_DEST),
            ]);
            list.CopyResource(&quad, &src);
            list.ResourceBarrier(&[
                barrier(&quad, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_COMMON),
                barrier(&src, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_COMMON),
            ]);
            list.Close().map_err(|e| format!("{e}"))?;
            vr_queue.Wait(&rt.copy_fence, cur.fence_val).map_err(|e| format!("{e}"))?;
            let command_list: ID3D12CommandList = list.cast().map_err(|e| format!("{e}"))?;
            vr_queue.ExecuteCommandLists(&[Some(command_list)]);
            fence_val += 1;
            vr_queue.Signal(&fence, fence_val).map_err(|e| format!("{e}"))?;
            if fence.GetCompletedValue() < fence_val {
                fence.SetEventOnCompletion(fence_val, Default::default()).map_err(|e| format!("{e}"))?;
            }
            Ok(())
        })();
        xr.release_quad_image();
        match recorded {
            Ok(()) => {
                xr.set_quad_visible(true, cur.width as f32 / cur.height.max(1) as f32);
                xr.end_frame_quad(&frame);
            }
            Err(e) => {
                if !logged_quad_error {
                    logged_quad_error = true;
                    tracing::warn!(error = %e, "vr: virtual screen copy failed");
                }
                xr.end_frame_empty(&frame);
            }
        }
    }
    unsafe {
        let _ = CloseHandle(fence_event);
    }
    drop((allocator, list, fence));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vicki_vr_accepts_truthy_values_only() {
        for on in ["1", "true", "TRUE", "yes", "on", " On "] {
            assert!(parse_bool(on), "{on}");
        }
        for off in ["", "0", "false", "no", "off", "2", "enable"] {
            assert!(!parse_bool(off), "{off}");
        }
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn yaw_pitch_quaternion_round_trips_and_residual_is_roll() {
        let (yaw, pitch) = (0.4f32, -0.25f32);
        let q = q_mul(q_from_yaw(yaw), q_from_pitch(pitch));
        let (y, p, r) = quat_to_ypr(q);
        assert!(near(y, yaw) && near(p, pitch) && near(r, 0.0), "{y} {p} {r}");
        let roll = 0.2f32;
        let head = q_mul(q_mul(q_from_yaw(yaw), q_from_pitch(pitch)), q_from_z_roll(roll));
        let residual = q_mul(q.conj(), head);
        let (ry, rp, rr) = quat_to_ypr(residual);
        assert!(near(ry, 0.0) && near(rp, 0.0) && near(rr, roll), "{ry} {rp} {rr}");
        let m = q_to_mat3(residual);
        assert!(near(m[0], roll.cos()) && near(m[3], roll.sin()), "{m:?}");
    }

    #[test]
    fn eye_tangents_are_positive_outward_and_up() {
        let f = openxr::XrFovf { angleLeft: -1.0, angleRight: 0.8, angleUp: 0.9, angleDown: -1.1 };
        let t = eye_tangents(f);
        assert!(near(t[0], 1.0f32.tan()) && near(t[1], 0.8f32.tan()));
        assert!(near(t[2], 0.9f32.tan()) && near(t[3], 1.1f32.tan()));
    }

    #[test]
    fn hdr_meta_sets_the_hdr_flag() {
        let view = openxr::XrView {
            fov: openxr::XrFovf { angleLeft: -0.8, angleRight: 0.8, angleUp: 0.8, angleDown: -0.8 },
            ..Default::default()
        };
        let views = [view, view];
        let cur = SharedFrame {
            slot: 0,
            fence_val: 0,
            width: 1920,
            height: 1080,
            format: DXGI_FORMAT_R8G8B8A8_UNORM_SRGB,
            stereo: true,
            depth: None,
            meta: None,
            cam_q: Quat::IDENTITY,
            head_q: Quat::IDENTITY,
        };
        let meta = |hdr| FrameMeta { vfov_rad: 90f32.to_radians(), near: 0.1, far: 1000.0, depth_inverted: true, render: [1920, 1080], hdr };
        let c = stereo_constants(&cur, 1024, 1024, DXGI_FORMAT_R8G8B8A8_UNORM_SRGB, &views, None, &meta(true), false);
        assert_ne!(c.flags & stereo::F_HDR, 0);
        let c = stereo_constants(&cur, 1024, 1024, DXGI_FORMAT_R8G8B8A8_UNORM_SRGB, &views, None, &meta(false), false);
        assert_eq!(c.flags & stereo::F_HDR, 0);
    }

    fn frame_for(cam_q: Quat, head_q: Quat) -> SharedFrame {
        SharedFrame {
            slot: 0,
            fence_val: 0,
            width: 1920,
            height: 1080,
            format: DXGI_FORMAT_R8G8B8A8_UNORM_SRGB,
            stereo: true,
            depth: None,
            meta: None,
            cam_q,
            head_q,
        }
    }

    fn center_views() -> [openxr::XrView; 2] {
        let view = openxr::XrView {
            fov: openxr::XrFovf { angleLeft: -0.8, angleRight: 0.8, angleUp: 0.8, angleDown: -0.8 },
            ..Default::default()
        };
        [view, view]
    }

    #[test]
    fn warp_reprojects_to_the_live_predicted_head_pose() {
        let (yaw, pitch) = (0.4f32, -0.2f32);
        let cam_q = q_mul(q_from_yaw(yaw), q_from_pitch(pitch));
        let roll = 0.15f32;
        let frame_head = q_mul(cam_q, q_from_z_roll(roll));
        let live = q_mul(
            q_from_yaw(yaw + 0.12),
            q_mul(q_from_pitch(pitch + 0.06), q_from_z_roll(roll + 0.03)),
        );
        let cur = frame_for(cam_q, frame_head);
        let meta = FrameMeta { vfov_rad: 90f32.to_radians(), near: 0.1, far: 1000.0, depth_inverted: true, render: [1920, 1080], hdr: false };
        let views = center_views();
        let c = stereo_constants(&cur, 1024, 1024, DXGI_FORMAT_R8G8B8A8_UNORM_SRGB, &views, Some(live), &meta, false);
        let delta = q_mul(cam_q.conj(), live).norm();
        let want = q_to_mat3(delta);
        for (i, (got, want)) in c.rot.iter().zip(want.iter()).enumerate() {
            assert!((got - want).abs() < 1e-5, "rot[{i}]: {got} against {want}");
        }
        let roll_only = q_to_mat3(q_mul(cam_q.conj(), frame_head));
        assert!((0..9).any(|i| (c.rot[i] - roll_only[i]).abs() > 0.05), "yaw/pitch change is warped: {:?}", c.rot);
        let (_, _, rr) = quat_to_ypr(delta);
        assert!(near(c.roll_rad, rr));
        assert!(near(c.sharp, STEREO_SHARPEN) && c.sharp > 0.0);
    }

    #[test]
    fn warp_without_a_live_pose_uses_the_frame_head_roll() {
        let cam_q = q_mul(q_from_yaw(0.4), q_from_pitch(-0.2));
        let roll = 0.2f32;
        let cur = frame_for(cam_q, q_mul(cam_q, q_from_z_roll(roll)));
        let meta = FrameMeta { vfov_rad: 90f32.to_radians(), near: 0.1, far: 1000.0, depth_inverted: true, render: [1920, 1080], hdr: false };
        let views = center_views();
        let c = stereo_constants(&cur, 1024, 1024, DXGI_FORMAT_R8G8B8A8_UNORM_SRGB, &views, None, &meta, false);
        assert!(near(c.rot[0], roll.cos()) && near(c.rot[3], roll.sin()), "{:?}", c.rot);
        assert!(near(c.roll_rad, roll));
    }

    #[test]
    fn live_head_pose_is_relative_to_the_reference_and_rejects_bad_poses() {
        let reference = q_from_yaw(1.0);
        let mut views = center_views();
        let q = q_mul(reference, q_from_yaw(0.3));
        views[0].pose.orientation = openxr::XrQuaternionf { x: q.x, y: q.y, z: q.z, w: q.w };
        let rel = live_head_rel(Some(reference), true, &views).unwrap();
        assert!(near(rel.y, q_from_yaw(0.3).y) && near(rel.w, q_from_yaw(0.3).w), "{rel:?}");
        assert!(live_head_rel(Some(reference), false, &views).is_none());
        assert!(live_head_rel(None, true, &views).is_none());
        views[0].pose.orientation = openxr::XrQuaternionf { x: f32::NAN, y: 0.0, z: 0.0, w: 1.0 };
        assert!(live_head_rel(Some(reference), true, &views).is_none());
    }

    #[test]
    fn room_offset_is_in_the_head_yaw_frame() {
        let yaw = 1.1f32;
        let abs = q_from_yaw(yaw);
        let delta = q_rotate(abs, [0.2, 0.15, -0.3]);
        let local = room_offset(abs, delta);
        for (got, want) in local.iter().zip([0.2, 0.15, -0.3]) {
            assert!((got - want).abs() < 1e-5, "{local:?}");
        }
    }

    #[test]
    fn head_offset_dead_zone_and_clamp() {
        let mut hold = [0.0f32, 0.0, 0.0];
        hold_zone(&mut hold, [0.005, 0.0, 0.0], SIX_DOF_DEAD_M);
        assert_eq!(hold, [0.0, 0.0, 0.0]);
        hold_zone(&mut hold, [0.02, 0.0, 0.0], SIX_DOF_DEAD_M);
        assert!((hold[0] - 0.01).abs() < 1e-6, "{hold:?}");
        assert!(SIX_DOF_LIMIT_M > 1.0);
    }

    #[test]
    fn camera_head_filter_smooths_small_motion_and_follows_fast_turns() {
        let raw = q_from_yaw(0.002);
        let smoothed = smooth_cam_head(Some((Quat::IDENTITY, 0.0)), raw, 11.0);
        assert!(smoothed.y > 0.0 && smoothed.y < raw.y, "{smoothed:?}");
        let fast = q_from_yaw(0.4);
        assert_eq!(smooth_cam_head(Some((Quat::IDENTITY, 0.0)), fast, 11.0), fast);
    }
}
