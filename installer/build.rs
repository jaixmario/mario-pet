use std::path::Path;
use std::process::Command;

include!("../icon_res.rs");

fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let manifest_path = Path::new(&manifest_dir).join("src").join("app.manifest");
    let icon_rs_path = Path::new(&manifest_dir).join("..").join("icon_res.rs");
    println!("cargo:rerun-if-changed={}", manifest_path.display());
    println!("cargo:rerun-if-changed={}", icon_rs_path.display());

    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let target = std::env::var("TARGET").unwrap_or_default();
    let out_dir = std::env::var("OUT_DIR").unwrap();

    if target_env == "msvc" {
        println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}",
            manifest_path.display()
        );
        let res_path = Path::new(&out_dir).join("mario_icon.res");
        write_mario_icon_res(&res_path);
        println!("cargo:rustc-link-arg-bins={}", res_path.display());
    } else if target_env == "gnu" {
        let res_path = Path::new(&out_dir).join("mario_all.res");
        let obj_path = Path::new(&out_dir).join("mario_all.o");
        write_mario_res_with_manifest(&res_path, Some(&manifest_path));
        let status = Command::new("x86_64-w64-mingw32-windres")
            .args(["-J", "res", "-O", "coff", "-i"])
            .arg(&res_path)
            .arg("-o")
            .arg(&obj_path)
            .status()
            .expect("failed to invoke x86_64-w64-mingw32-windres");
        assert!(status.success(), "windres failed");
        println!("cargo:rustc-link-arg-bins={}", obj_path.display());
        println!("cargo:rustc-link-arg-bins=-static-libgcc");
    }

    let payload_out = Path::new(&out_dir).join("payload.bin");
    let target_widget = Path::new(&manifest_dir)
        .join("..")
        .join("target")
        .join(&target)
        .join("release")
        .join("mario-widget.exe");
    let host_widget = Path::new(&manifest_dir)
        .join("..")
        .join("target")
        .join("release")
        .join("mario-widget.exe");
    let widget_bin = if target_widget.exists() {
        target_widget
    } else {
        host_widget
    };

    println!("cargo:rerun-if-changed={}", widget_bin.display());
    println!("cargo:rustc-check-cfg=cfg(has_embedded_payload)");

    if widget_bin.exists() {
        std::fs::copy(&widget_bin, &payload_out).expect("failed to copy mario-widget.exe");
        println!("cargo:rustc-cfg=has_embedded_payload");
    } else {
        std::fs::write(&payload_out, &[]).expect("failed to write empty payload placeholder");
    }
}
