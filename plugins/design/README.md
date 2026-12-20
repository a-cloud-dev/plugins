# Design for a.cloud

Design opens native `.figcraft` files from Drive in the [original FigCraft web editor](https://github.com/storytold/figcraft), not a screenshot or a separate hosted application. Use FigCraft’s canvas, layers, components, auto layout and prototypes. Drive permissions still govern whether the embedded editor may write the original.

- **Save** writes the original `.figcraft` to Drive with the existing file revision check. The engine considers it saved only after Drive confirms that precise save.
- **Save As** downloads a separate native copy after a.cloud asks you to confirm. Further saves in that copied tab cannot overwrite the original Drive file. PNG, JPEG, WebP, SVG, and PDF exports are also separate downloads.
- **Figma import is best effort.** Open a `.fig` from Drive in the Figma import view; it opens in memory and can only be saved as a separate `.figcraft` copy. You can also import a compatible Figma REST export in the File menu. Design never overwrites Figma originals and does not promise a lossless Figma round trip.
- The editor’s native rendering needs WebGL2 or WebGPU. The sandbox does not permit outbound network connections; FigCraft’s standalone collaboration server is not part of this package. This package’s sharing is a.cloud Drive permissions and revision-safe saves, not simultaneous live editing.

## Build and verify

Install the Rust `wasm32-unknown-unknown` target, Python 3.11+ and `zstd`. From the plugin repository:

```sh
python3 tools/build_acpkg.py --plugin design --out dist
```

The build pulls the pinned FigCraft web release, verifies its published SHA-256, then builds the sandbox-compatible HTML and packages the runtime. To use a previously downloaded copy, set `FIGCRAFT_WEB_ARCHIVE` to that ZIP; it is verified in the same way. The generated editor and its third-party license copies are not committed to this source repository. The archive is checked against the a.cloud package size limit.

To smoke test the original embedded editor with Chromium:

```sh
python3 plugins/design/tools/bundle.py
npx playwright install chromium --only-shell
node --test plugins/design/tests/editor.mjs
```

The test loads the embedded UI under the same opaque iframe and CSP as a.cloud, opens the engine-generated blank archive, edits and saves it, and reloads the edited document. For a known Figma test fixture, set `FIGCRAFT_TEST_FIG` to its absolute path.

## Upstream attribution

This package embeds FigCraft **v0.21.0** (source commit `8484515ecdaaeb1da86e4a452cad52b4d9bd5857`) from [Storytold](https://github.com/storytold/figcraft/releases/tag/v0.21.0), available under the upstream MIT or Apache 2.0 licenses. The distributable copies the upstream license files, NOTICE and bundled font licenses unchanged. Only the web startup wrapper and the a.cloud message bridge are adapted; this is not endorsed by Figma or Storytold. `assets/blank.figcraft` is an empty document serialized by that pinned upstream editor.

The showcase was recorded in the packaged editor, using the [Ridgeline example designs](https://github.com/storytold/figcraft/tree/v0.21.0/examples) by the ArtCraft team. The screenshots and video depict the actual editor.
