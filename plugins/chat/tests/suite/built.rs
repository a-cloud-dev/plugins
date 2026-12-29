use std::fmt::Write;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

const HOW: &str = "run sealed/build.sh, then commit sealed/built.sha256";
const BESIDE: [&str; 4] = [
    "Cargo.lock",
    "Cargo.toml",
    "build.sh",
    "rust-toolchain.toml",
];

fn root(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

fn sum(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut text, byte| {
            write!(text, "{byte:02x}").expect("text takes everything");
            text
        })
}

fn here() -> String {
    let told = std::process::Command::new("rustc").arg("-vV").output();
    let told = String::from_utf8(told.expect("rustc").stdout).expect("words");
    let host = told.lines().find_map(|line| line.strip_prefix("host: "));
    host.expect("a platform").to_owned()
}

fn scripts(folder: &Path, prefix: &str, found: &mut Vec<String>) {
    for entry in std::fs::read_dir(folder).expect("the sources") {
        let entry = entry.expect("a source");
        let name = format!("{prefix}/{}", entry.file_name().to_string_lossy());
        if entry.path().is_dir() {
            scripts(&entry.path(), &name, found);
        } else if Path::new(&name).extension().is_some_and(|end| end == "rs") {
            found.push(name);
        }
    }
}

fn sources() -> String {
    let mut names: Vec<String> = BESIDE.map(str::to_owned).to_vec();
    scripts(&root("sealed/src"), "src", &mut names);
    names.sort();
    let lines = names.iter().map(|name| {
        let bytes = std::fs::read(root("sealed").join(name)).expect("a source");
        format!("{}  {name}\n", sum(&bytes))
    });
    sum(lines.collect::<String>().as_bytes())
}

#[test]
fn the_keys_for_the_browser_are_built_from_these_sources() {
    let record = std::fs::read_to_string(root("sealed/built.sha256")).expect(HOW);
    let mut lines = record.lines().filter_map(|line| line.split_once("  "));
    assert_eq!(lines.next(), Some((sources().as_str(), "sources")), "{HOW}");
    let platform = lines.next().filter(|(_, name)| *name == "platform");
    let (platform, _) = platform.expect(HOW);
    let files: Vec<_> = lines.collect();
    assert_eq!(files.len(), 2);
    if cfg!(not(key_library)) {
        return;
    }
    for (wanted, name) in files {
        let file = std::fs::read(root("surface/assets/keys").join(name)).expect(HOW);
        if sum(&file) == wanted {
            continue;
        }
        assert_ne!(platform, here(), "{name}: {HOW}");
        eprintln!("{name} was made here, the record belongs to {platform}: do not publish it");
    }
}
