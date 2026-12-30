use std::path::Path;

const ASSETS: &str = "surface/assets";

fn main() {
    println!("cargo::rustc-check-cfg=cfg(key_library)");
    println!("cargo::rerun-if-changed={ASSETS}");
    let is_there = ["keys/keys.js", "keys/keys_bg.wasm"]
        .iter()
        .all(|file| Path::new(ASSETS).join(file).is_file());
    if is_there {
        println!("cargo::rustc-cfg=key_library");
    }
}
