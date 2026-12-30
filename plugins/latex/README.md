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
`LATEX_ENGINE`. Whoever has the address of the first one sets it in `LATEX_ENGINE_FROM`; `./engine/take.sh` fetches it, compares it
with `engine/release.txt` and unpacks it in `surface/assets`. `./build.sh latex` at the root of this repository does that by itself.

After a change in `engine/worker` only this is needed:

```bash
./engine/bundle.sh
```

`samples/` holds the documents the app is tried with: an article, slides and a drawing. `node samples/make.mjs` adds their pictures and a long thesis. All are written for this app.
