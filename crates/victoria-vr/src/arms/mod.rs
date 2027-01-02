//! Controller arm IK, hand fingers and held props (LarpCity VR, ported from larp-vr's
//! `crates/larp-hle/src/arm_ik.rs`, `gunplay.rs` and `body.rs`, GPL-3.0-or-later, see
//! `docs/credits.md`).
//!
//! The game's own arm pose is replaced on the render thread, at the player's two skinning
//! palette builders (`arm_ik::before`), and attached props (weapons and other held things) are
//! moved to the posed right hand at the attachment callback (`arm_ik::attached`). The camera
//! hook reports the rendered camera each frame (`arm_ik::camera`), and the OpenXR worker
//! publishes the two controller grip poses relative to the head for it (`arms::vr::grip_samples`).
//! With `VICKI_VR` off, or no controller poses, nothing reaches the game.
//!
//! The title's addresses are the ones larp-vr uses for build 1.0.2.1 (`arm_palettes[0]`
//! `0x4E332B0`, `arm_palettes[1]` `0x534D620`, `prop_matrix` `0x4FAA1D0`, `prop_lookup`
//! `0x50ED6C0`, weapon fire `0x0E0A130`, draw `0x35AB540`, reload `0x16979F0`); each engine
//! installs the detours with its own loader in its `vr_cam.rs`.

pub mod vr;

#[allow(dead_code, unused_variables, unused_assignments)]
mod arm_ik;
pub use arm_ik::{Restore, attached, before, camera, enable_for_title, gunplay};
