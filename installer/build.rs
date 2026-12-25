use std::path::Path;

include!("../icon_res.rs");

fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let manifest_path = format!("{manifest_dir}\\src\\app.manifest");
    println!("cargo:rerun-if-changed={manifest_path}");
    println!("cargo:rerun-if-changed={manifest_dir}\\..\\icon_res.rs");
    println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg-bins=/MANIFESTINPUT:{manifest_path}");

    let out_dir = std::env::var("OUT_DIR").unwrap();
    let res_path = Path::new(&out_dir).join("mario_icon.res");
    write_mario_icon_res(&res_path);
    println!("cargo:rustc-link-arg-bins={}", res_path.display());

    let payload_out = Path::new(&out_dir).join("payload.bin");
    let widget_bin = Path::new(&manifest_dir)
        .join("..")
        .join("target")
        .join("release")
        .join("mario-widget.exe");

    println!("cargo:rerun-if-changed={}", widget_bin.display());
    println!("cargo:rustc-check-cfg=cfg(has_embedded_payload)");

    if widget_bin.exists() {
        std::fs::copy(&widget_bin, &payload_out).expect("failed to copy mario-widget.exe");
        println!("cargo:rustc-cfg=has_embedded_payload");
    } else {
        std::fs::write(&payload_out, &[]).expect("failed to write empty payload placeholder");
    }
}
