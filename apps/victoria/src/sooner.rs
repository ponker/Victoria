//! Functions of the title's that ours are in the place of, for they come to
//! the same sooner (`victoria-sooner`, which the native engine has too).
//!
//! Each group has a switch, on by default: `VICKI_SOONER_CURVES`,
//! `_HIDDEN`, `_WAITS`, `_BALLS`, `_KEYS`, `_STAGES`, `_MARKS`,
//! `_LINES` and `_GRIDS`. With `0` the title's own run. So they do
//! on a processor without AVX2, and where the code is another than the one
//! ours were compared with. With `VICKI_OCCLUSION_STATS=1` the one that it
//! times stays the title's.

use victoria_core::switch;

/// # Safety
/// The title is mapped at `base` and none of its code runs yet.
pub unsafe fn install(base: usize) {
    let timed = switch::on("VICKI_OCCLUSION_STATS");
    let wanted = |group: &victoria_sooner::Group| {
        !(timed && group.switch == "SOONER_HIDDEN")
            && switch::on_by_default(&format!("VICKI_{}", group.switch))
    };
    // SAFETY: by contract; the bytes are compared.
    let replace = |put, at, begins: &[u8; 5], ours| unsafe {
        match put {
            victoria_sooner::Put::Jump => victoria_loader::replace(at, begins, ours),
            victoria_sooner::Put::Call => victoria_loader::call_site(at, begins, ours),
        }
        .map_err(|e| e.to_string())
    };
    // SAFETY: by contract.
    for (group, done) in unsafe { victoria_sooner::place(base, wanted, replace) } {
        match done {
            Ok(()) => tracing::info!("{} by ours, sooner (VICKI_{})", group.name, group.switch),
            Err(why) => tracing::warn!("{} by the title's own: {why}", group.name),
        }
    }
}
