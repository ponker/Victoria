//! `victoria-native.exe` says which of Microsoft's Direct3D 12 runtimes it wants, as every program that brings one: by two names it exports.
#[path = "../../../build_support/identity.rs"]
mod identity;

use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../../build_support/identity.rs");
    identity::identity("rustc-link-arg-bins", "victoria-native.exe", "Mandy: starts the native engine");
    identity::identity("rustc-link-arg-cdylib", "victoria_native.dll", "Mandy: the native engine");
    // The launcher's icon, the same file `victoria.exe` and the launcher carry, on the engine's program.
    let ico = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/victoria-icon.ico");
    identity::icon("rustc-link-arg-bins", "victoria-native.exe", &ico);
    println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKVersion,DATA");
    println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKPath,DATA");
}
