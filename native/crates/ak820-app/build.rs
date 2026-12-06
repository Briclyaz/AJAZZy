use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon_res.o");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
        let obj = manifest_dir.join("assets").join("icon_res.o");
        if obj.exists() {
            println!("cargo:rustc-link-arg-bin=AK820-Driver={}", obj.display());
        }
    }
}
