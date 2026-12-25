# Office

Documents, spreadsheets and presentations for a.cloud, arranged as in Word, Excel and PowerPoint.

- `src/`: start page, templates, opening, saving, copies, exports. The files stay in the Drive of the person; the plugin keeps only the list of last files and the folder for new ones.
- `page/`: start page and the frame around the editor.
- `surface/`: the editor. `ui/` is common to all apps of the suite, `word/` belongs to documents, `sheet/` to spreadsheets, `slides/` to presentations. The ribbon is data in their `tabs/`.
- `surface/assets/`: the engine, built from `kit/office/`, and `licences.txt`, the licence texts of everything linked.
- `templates/`: own templates with invented content.

## Building

```bash
npm install --no-package-lock
```

```bash
acloud-plugin build
```

Each engine comes in two parts: `word.wasm` holds what opening and writing need, `word.rest.wasm` follows by itself; a command that needs it earlier waits for it.

The engine is committed because a build takes its own toolchain. To build it again (Rust with `wasm32-unknown-unknown`, `wasm-bindgen` 0.2.130, `wasm-opt` and `wasm-split` of Binaryen 133, Node 22):

```bash
../../kit/office/build.sh word grid deck
```

## Trying it

```bash
acloud-plugin dev
```

The windows of the editor are tried in a frame sealed like the one of a.cloud, by click and by Enter (Node 22 and Playwright with Chromium, after `acloud-plugin build`):

```bash
node --test tests/browser/windows.mjs tests/browser/menus.mjs tests/browser/proof.mjs tests/browser/handouts.mjs tests/browser/bar.mjs
```

`SCORECARD.md` says what stands, `CORE-REQUESTS.md` what the platform lacks.
