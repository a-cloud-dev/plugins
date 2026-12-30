# LaTeX

Writes LaTeX documents, alone or together, with the finished page beside the text. Yardstick: Overleaf.

## How it is built

- `src/` is the server part: projects, files, sharing, comments and versions. It never typesets.
- `page/` is the list of projects and the frame around the editor.
- `surface/` is the editor. It runs in a sealed frame. `core/` holds the shared text, `editor/` the writing, `tex/` the typesetting, `pdf/` the pages.
- `engine/` builds the programs of TeX Live 2026 and Biber as WebAssembly and packs the packages and fonts. They run in a worker of the browser.

A document is a program from a stranger. It sees its own project and the packages, in memory. It has no shell and no network.

## Working on it

```bash
npm install
```

The engine is not in git. This builds it into `surface/assets` and needs Docker, Node 22 and about 30 GB of space:

```bash
./engine/engine.sh
```

It also leaves `latex-engine.tar.xz` and `latex-engine-sources.tar.xz` with their checksums in the folder `release` of
`LATEX_ENGINE`. Whoever has the first one puts it in `engine/built/got` and runs `LATEX_ENGINE_FROM=<its https address> ./engine/take.sh`.

After a change in `engine/worker` only this is needed:

```bash
./engine/bundle.sh
```

`samples/` holds the four documents the app is tried with. All are written for this app.
