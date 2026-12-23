# Office

Documents and spreadsheets for a.cloud, arranged as in Word and Excel. Presentations follow in the same plugin.

- `src/`: start page, templates, opening, saving, copies, exports. The files stay in the Drive of the person; the plugin keeps only the list of last files and the folder for new ones.
- `page/`: start page and the frame around the editor.
- `surface/`: the editor. `ui/` is common to all apps of the suite, `word/` belongs to documents, `sheet/` to spreadsheets. The ribbon is data in their `tabs/`.
- `surface/assets/`: the engine, built from `kit/office/`, and `licences.txt`, the licence texts of everything linked.
- `templates/`: own templates with invented content.

## Building

```bash
npm install --no-package-lock
```

```bash
acloud-plugin build
```

The engine is committed because a build takes its own toolchain. To build it again (Rust with `wasm32-unknown-unknown`, `wasm-bindgen` 0.2.130, `wasm-opt`):

```bash
../../kit/office/build.sh word grid
```

## Trying it

```bash
acloud-plugin dev
```

`SCORECARD.md` says what stands, `CORE-REQUESTS.md` what the platform lacks.
