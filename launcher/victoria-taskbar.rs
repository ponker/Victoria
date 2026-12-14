// SPDX-License-Identifier: GPL-3.0-or-later

/// The launcher and LARP are separate processes with one Windows taskbar group.
#[cfg(windows)]
pub fn share_taskbar_button() {
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SetCurrentProcessExplicitAppUserModelID(id: *const u16) -> i32;
    }
    let id: Vec<u16> = "Victoria.Launcher".encode_utf16().chain([0]).collect();
    // SAFETY: a NUL-terminated UTF-16 string valid for the call.
    unsafe { SetCurrentProcessExplicitAppUserModelID(id.as_ptr()) };
}
