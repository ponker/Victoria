//! The VR state the ported LarpCity arm IK asks for (`victoria_vr::arms`).
//!
//! The settings of larp-vr's F10 panel (`comfort.rs`) and weapon calibration (`weapon_calib.rs`)
//! are fixed here to the defaults larp-vr ships with, since Victoria has no VR options panel yet.
//! The pose data, the camera state and the engine predicates come from the engines' camera hooks.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub use crate::GripSample;
pub use crate::openxr::VrControllerState;

/// One controller's grip pose relative to the head, in the head's yaw/pitch frame (`[right, up,
/// back]` metres), and the hand's forward and up vectors there.
pub fn controller_state() -> VrControllerState {
    crate::controller_state()
}

/// The latest hand poses, or `None` when stale or not tracked. See [`crate::grip_samples`].
pub fn grip_samples() -> Option<[Option<GripSample>; 2]> {
    crate::grip_samples()
}

/// Writes one line to the log, as larp-vr's `vr::log_msg` does.
pub fn log_msg(msg: &str) {
    tracing::info!("{msg}");
}

/// 6DoF motion controls with this arm IK (`tracked_hands = 1`).
pub fn larp_arms() -> bool {
    crate::active()
}

/// Head tracking is live now (the display worker has seen a tracked head pose).
pub fn head_tracking_live() -> bool {
    crate::head_active()
}

static FIRST_PERSON: AtomicBool = AtomicBool::new(true);
static IN_VEHICLE: AtomicBool = AtomicBool::new(false);
static CINEMATIC: AtomicBool = AtomicBool::new(false);
static LOOK_LOCKED: AtomicBool = AtomicBool::new(false);

/// The engine's first-person view is on.
pub fn first_person_on() -> bool {
    FIRST_PERSON.load(Ordering::Relaxed)
}

/// Sets whether the engine's first-person view is on (VR turns it on at start).
pub fn set_first_person(on: bool) {
    FIRST_PERSON.store(on, Ordering::Relaxed);
}

/// The player sits in a vehicle, where the arms stay with the title.
pub fn in_vehicle() -> bool {
    IN_VEHICLE.load(Ordering::Relaxed)
}

/// Set by the camera hook each frame.
pub fn set_in_vehicle(on: bool) {
    IN_VEHICLE.store(on, Ordering::Relaxed);
}

/// A cinematic or other non-gameplay camera is rendering.
pub fn cinematic_camera_active() -> bool {
    CINEMATIC.load(Ordering::Relaxed)
}

/// Set by the camera hook when the engine knows it.
pub fn set_cinematic_camera_active(on: bool) {
    CINEMATIC.store(on, Ordering::Relaxed);
}

/// The title locks the look camera now (scope raise, minigame, transition).
pub fn look_locked() -> bool {
    LOOK_LOCKED.load(Ordering::Relaxed)
}

/// Set by the camera hook when the engine knows it.
pub fn set_look_locked(on: bool) {
    LOOK_LOCKED.store(on, Ordering::Relaxed);
}

// ---- The arm IK's options (larp-vr's defaults, `comfort.rs`) ----

/// Virtual stock for two-handed weapons: 0 off, 1 low, 2 medium, 3 high.
pub fn virtual_stock() -> u32 {
    0
}

/// How the left hand takes a weapon: 0 left trigger near it, 1 automatically when near.
pub fn two_hand_grab() -> u32 {
    0
}

/// Weapon magazines, slides and finger poses by hand.
pub fn manual_reload() -> u32 {
    0
}

/// Finger poses on the weapon in the hand.
pub fn weapon_fingers() -> u32 {
    1
}

/// How a revolver is loaded: 0 round by round, 1 all rounds together.
pub fn revolver_reload() -> u32 {
    1
}

/// Pump shotguns: 0 the title pumps, 1 the left hand does after each shot.
pub fn shotgun_pump() -> u32 {
    0
}

/// Whether the weapon in the hand takes the newest camera's place instead of the last arm pose's.
pub fn weapon_sync() -> u32 {
    1
}

/// How hard a shot throws the weapon in the hands: 0 not at all, 1 light, 2 medium, 3 strong.
pub fn weapon_recoil() -> u32 {
    0
}

/// Shots start at the muzzle along the barrel.
pub fn barrel_shots() -> u32 {
    0
}

/// The player's body around the hands: 0 arms only, 1 arms, 2 arms and body.
pub fn body_ik() -> u32 {
    0
}

/// Per-hand fist-curl levels when unarmed; the title's own fist poses are kept.
pub fn unarmed_fist_levels() -> [f32; 2] {
    [0.0, 0.0]
}

/// A blade or club is in the right hand (read by the VR hand/melee code; unused here yet).
pub fn set_melee_in_hand(_yes: bool) {}

/// The view-space axis of the held prop, for a HUD marker (unused here yet).
pub fn set_visual_attachment(_axis: Option<[f32; 3]>) {}

/// The muzzle's place from the view, while shots start there (unused here yet).
pub fn set_muzzle_in_view(_at: Option<[f32; 3]>) {}

// ---- Per-weapon calibration (larp-vr's `weapon_calib.rs`, memory only) ----

/// Fields of one weapon calibration: the weapon's six, then the support hand's six.
pub const CALIB_FIELDS: usize = 12;
/// What a weapon without its own calibration uses: 11 degrees of pitch down.
const CALIB_DEFAULT: [i16; CALIB_FIELDS] = [0, 0, 0, -11, 0, 0, 0, 0, 0, 0, 0, 0];

struct Held {
    id: u32,
    size: f32,
    seen_ms: u64,
}
static HELD: Mutex<Held> = Mutex::new(Held { id: 0, size: 0.0, seen_ms: 0 });
static GRIPS: Mutex<Option<HashMap<u32, [f32; 4]>>> = Mutex::new(None);

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Called by the attachment hook for everything the right hand carries. Returns the weapon whose
/// calibration applies: `id`, or the weapon in hand when this is a smaller part drawn along with
/// it (a magazine), which has to move with the weapon.
pub fn note_weapon_in_hand(id: u32, size: f32, stable: bool, weapon: bool) -> u32 {
    let _ = stable;
    if id == 0 {
        return 0;
    }
    let now = now_ms();
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    if held.id == id {
        held.seen_ms = now;
        return id;
    }
    if !weapon && held.id != 0 && now.saturating_sub(held.seen_ms) < 150 && size <= held.size {
        return held.id;
    }
    *held = Held { id, size, seen_ms: now };
    id
}

/// The calibration of one weapon model (the default when it has none of its own).
pub fn weapon_calib(id: u32) -> [i16; CALIB_FIELDS] {
    if id == 0 { [0; CALIB_FIELDS] } else { CALIB_DEFAULT }
}

/// Whether the player calibrated this weapon model (none are saved here).
pub fn weapon_is_calibrated(_id: u32) -> bool {
    false
}

/// The rotation this weapon is held at, when known.
pub fn weapon_grip(id: u32) -> Option<[f32; 4]> {
    GRIPS.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|g| g.get(&id).copied())
}

/// Offers the rotation a weapon was seen held still at; kept the first time. Returns whether it
/// is kept.
pub fn learn_weapon_grip(id: u32, grip: [f32; 4]) -> bool {
    if id == 0 {
        return false;
    }
    let mut grips = GRIPS.lock().unwrap_or_else(|e| e.into_inner());
    let table = grips.get_or_insert_with(HashMap::new);
    let fixed = table.contains_key(&id);
    if !fixed {
        table.insert(id, grip);
    }
    !fixed
}
