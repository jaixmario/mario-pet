use std::path::Path;
use std::process::Command;

include!("icon_res.rs");

fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let manifest_path = Path::new(&manifest_dir).join("src").join("app.manifest");
    let icon_rs_path = Path::new(&manifest_dir).join("icon_res.rs");
    println!("cargo:rerun-if-changed={}", manifest_path.display());
    println!("cargo:rerun-if-changed={}", icon_rs_path.display());

    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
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
}
