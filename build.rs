use std::path::Path;

include!("icon_res.rs");

fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let manifest_path = format!("{manifest_dir}\\src\\app.manifest");
    println!("cargo:rerun-if-changed={manifest_path}");
    println!("cargo:rerun-if-changed={manifest_dir}\\icon_res.rs");
    println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg-bins=/MANIFESTINPUT:{manifest_path}");

    let out_dir = std::env::var("OUT_DIR").unwrap();
    let res_path = Path::new(&out_dir).join("mario_icon.res");
    write_mario_icon_res(&res_path);
    println!("cargo:rustc-link-arg-bins={}", res_path.display());
}
