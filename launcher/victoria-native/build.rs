// SPDX-License-Identifier: GPL-3.0-or-later

//! The exe's own icon: Victoria's VI mark (launcher/victoria-app.ico), so Explorer, the taskbar and shortcuts show
//! it instead of Windows' generic executable icon.

fn main() {
    let icon = "../victoria-app.ico";
    println!("cargo:rerun-if-changed={icon}");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon(icon);
        res.compile().expect("embedding the exe's icon (needs the Windows SDK's rc.exe)");
    }
}
