# Design for a.cloud

Design is an a.cloud workspace backed by the pinned FigCraft Rust/WASM engine, not the FigCraft
application or an iframe. On compatible a.cloud servers it uses the host application's Design
interface and Drive file permissions. The plugin bundles a dedicated engine worker and never
requests a standalone FigCraft account or application.

- Native `.figcraft` open, including editable text, frames, rectangles and revision-checked save.
- Best-effort Figma `.fig` import as a separate `.figcraft` copy; the original is never overwritten.
- Real rendering from FigCraft's headless CPU renderer. Rendering and file parsing run off the UI thread.
- Native design UI and editor feature availability depend on the target a.cloud version. No Figma
  round-trip promise. Old screenshots of the embedded application are not distributed.

## Package

Build the pinned worker in the a.cloud core repository's `crates/design-engine/README.md`. Point
`FIGCRAFT_ENGINE_DIST` to that output directory, then run:

```sh
python3 tools/build_acpkg.py --plugin design --out dist
```

The package enforces the compressed 16 MiB and unpacked 48 MiB upload caps. The worker's FigCraft
v0.21.0 license, notices and font licenses travel with it.
