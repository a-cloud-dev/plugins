# What is replaced in the engine, and why

The engine is pdfcraft at `9744bd9cede1912687605f296463d94954346440`. Its source is not changed. Three of its crates are left out of the browser modules. A crate of the same name and version, with the same public functions, stands in their place through `[patch]` in `Cargo.toml`. Their names, types and public signatures come from pdfcraft, and so do some short bodies, above all in `scripts/src/seen.rs`, `recognition/src/confidence.rs` and `recognition/src/languages.rs`. The rest was written here.

Source of what was taken over: [pdfcraft](https://github.com/storytold/pdfcraft), crates `sign`, `js` and `ocr` at the commit above, Copyright (c) 2026 ArtCraft Team and the PdfCraft contributors, MIT OR Apache-2.0.

| Crate | Replaced by | Why | What a person notices |
| --- | --- | --- | --- |
| `pdfcraft-sign` | `signatures` | It brings `rsa`, which has an open advisory (RUSTSEC-2023-0071). No advisory is ignored here, so the crate may not be linked | The engine only finds signatures. The page itself compares the signed content (`plugins/pdf/surface/core/unchanged.ts`) and says whether it is unchanged. Who signed is not checked, and it never says "valid". Signing with a certificate is not offered |
| `pdfcraft-js` | `scripts` | Scripts in a PDF never run. What is not linked cannot run by mistake. It also makes the module smaller | The usual sums, checks and formats are recognised in the text of the script and worked out by the engine without running it (`editor/src/wants.rs`, `editor/src/formats.rs`). What any other script would do is not done |
| `pdfcraft-ocr` | `recognition` | The recogniser would make the module larger | Nothing: scans are read by Tesseract in a worker of its own, see `reader.sh` |

Tests that hold this: `editor/tests/suite/scripts.rs`, and `cargo deny check` with `ignore = []`.

When the engine moves to a newer commit: change the commit in `Cargo.toml` and in `recognition/Cargo.toml`, build, and compare the public functions of the three crates with those here. A missing one shows as an error of the compiler.
