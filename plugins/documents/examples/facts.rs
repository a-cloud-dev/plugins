use std::io::{Read, Write};

use documents::facts::{Leaf, of};

fn main() -> std::io::Result<()> {
    let mut out = std::io::stdout().lock();
    for path in std::env::args().skip(1) {
        let mut text = String::new();
        std::fs::File::open(&path)?.read_to_string(&mut text)?;
        let leaves: Vec<Leaf<'_>> = text
            .split('\u{c}')
            .map(|text| Leaf { text, sure: None })
            .collect();
        let facts = of(&leaves, "2026-12-29");
        let line = acloud::serde_json::json!({ "file": path, "facts": facts });
        writeln!(out, "{line}")?;
    }
    Ok(())
}
