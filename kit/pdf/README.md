# The PDF engine for the browser

Two modules with the same interface, built from the engine crates of [pdfcraft](https://github.com/storytold/pdfcraft) (MIT OR Apache-2.0) and [craft-libs](https://github.com/storytold/craft-libs), at fixed commits:

| Folder | What |
| --- | --- |
| `view` | reading, drawing, searching; loads first |
| `editor` | everything else; loads after the first page of a file that may be changed, and takes over with the first change |
| `pages` | what both share: the shape of the answers |
| `signatures` | in place of `pdfcraft-sign`: finds signatures, has no keys |
| `scripts` | in place of `pdfcraft-js`: scripts are never run |
| `recognition` | in place of `pdfcraft-ocr`: no recogniser, no models; the reader of scans below does that |
| `worker` | the worker around a module, and the one that reads scans |

The three replacements come in through `[patch]` in `Cargo.toml`; the engine itself is unchanged. The reasons are in [docs/replacements.md](docs/replacements.md). With them `rsa`, the script machine and the recogniser of pdfcraft are not part of what ships. When the engine moves to a newer commit, change it in `Cargo.toml` and in `recognition/Cargo.toml`.

```bash
cargo test
```

```bash
./build.sh
```

`build.sh` needs `wasm-bindgen` 0.2.130 and `wasm-opt`, takes about 17 minutes and writes to `plugins/pdf/surface/assets`, with the licence texts of everything inside. `licences/data.toml` names every font, colour profile and table inside, with its source and licence; `licences.py` compares it with the built files, byte by byte, and stops when something is inside that is not named or named that is not inside.

```bash
./reader.sh
```

`reader.sh` puts the reader of scans there: Tesseract as wasm from `tesseract.js-core` 6.1.2 and the models for German, English, French, Italian, Dutch, Polish, Portuguese, Spanish and Turkish of `tessdata_fast` 4.1.0. The downloads are checked against `reader.sha256`; the licence texts lie in `licences/reading`.
