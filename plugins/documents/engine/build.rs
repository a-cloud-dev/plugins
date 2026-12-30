use std::{env, fs, path::Path};

fn pack(built: &Path) -> std::io::Result<()> {
    let model = built.join("deu.traineddata");
    println!("cargo:rerun-if-changed={}", model.display());
    let packed = miniz_oxide::deflate::compress_to_vec(&fs::read(model)?, 10);
    let out = env::var("OUT_DIR").unwrap_or_default();
    fs::write(Path::new(&out).join("model"), packed)
}

fn main() {
    let root = env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let built = Path::new(&root).join("target/reading");
    let is_server = env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|arch| arch == "wasm32");
    let library = if is_server {
        "reading-server"
    } else {
        "reading-tests"
    };
    let file = built.join(format!("lib{library}.a"));
    println!("cargo:rerun-if-changed={}", file.display());
    if !file.exists() {
        println!(
            "cargo:error=The reading engine is not built. Run plugins/documents/engine/engine.sh once."
        );
        return;
    }
    if let Err(error) = pack(&built) {
        println!("cargo:error=The model could not be packed: {error}");
        return;
    }
    println!("cargo:rustc-link-search=native={}", built.display());
    println!("cargo:rustc-link-lib=static={library}");
    if !is_server {
        let is_mac = env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "macos");
        println!(
            "cargo:rustc-link-lib=dylib={}",
            if is_mac { "c++" } else { "stdc++" }
        );
    }
}
