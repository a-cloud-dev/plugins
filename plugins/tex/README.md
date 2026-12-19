# TeX Editor

Create multi-file LaTeX projects directly under `Drive/TeX` from publication templates (Blank, Article, Two-Column Journal, Thesis) or open any `.tex` / `.ltx` file from Drive. Built 100% on a.cloud's Material 3 component library with an Overleaf-class split workspace, built-in package manager, real BibTeX compilation, multi-user collaboration, and AI assistant integration.

## Features

- **Project File Tree & Reading-Order Outline**: Browse nested folders (`sections/`, `chapters/`, `packages/`), create `.tex`, `.bib`, `.sty`, `.cls`, `.bst`, `.def`, or `.txt` files, rename/move or move to trash, choose the main compile root, insert `\input{…}` directives with one click, and navigate headings across all files in `\input{…}` reading order.
- **Packages & Libraries Manager**: Search 144 bundled TeX Live packages (`amsmath`, `booktabs`, `geometry`, `hyperref`, `xcolor`, `tikz`, `natbib`, `microtype`, `beamer`, `acmart`, …), install extra `.sty` libraries (`siunitx`, `listings`, `algorithm2e`, `cleveref`, `todonotes`, `framed`, `subcaption`, `lipsum`) into `packages/` with one click, or install custom `.sty`/`.cls` packages.
- **Full BibTeX Compiler & Citation Manager**: Multi-pass pdfTeX + built-in BibTeX engine (`plain`, `unsrt`, `alpha`, `abbrv`, `ieee`) resolves `\cite{…}` and renders the complete References section in the compiled PDF. Browse, search, add structured or raw BibTeX references, track cited status, and insert `\cite{key}` with one click.
- **Real Collaboration**: Share entire TeX projects via a.cloud's native Share dialog, see active collaborators and their file/line locations live, auto-sync remote saves, post line-anchored review comments persisted in PostgreSQL, and inspect/diff/restore saved file revisions in Version History.
- **AI LaTeX Assistant**: When AI is configured in a.cloud Admin, get in-editor LaTeX help (*Fix compile error*, *Write abstract*, *Booktabs table*, *Polish prose*, free-form chat) with 1-click LaTeX insertion and native AI Companion context.
- **Fast Local PDF & Pro Editing**: Warm persistent pdfTeX browser worker (~450–800 ms multi-file + BibTeX compile), Auto-compile, continuous multi-page PDF.js preview, clickable structured error/warning logs with editor gutter dots, Find & Replace (`Ctrl/Cmd+F`), Tab indentation, `\begin{…}` auto-close, resizable split panes, live word count, and confirmed PDF/Overleaf exports.

## Build

Run `node plugins/tex/tools/build-engine.mjs` from the repository root before building the web plugin. The script requires `curl`, `tar`, and `esbuild`. It verifies pinned source archives and generates the embedded worker and compressed TeX tree in `target/latex`. No compiler network requests occur at runtime.

## Licenses

[tstex 0.1.0](https://github.com/lsd-cat/tstex) is GPL-3.0-or-later and derives from pdfTeX. The pinned source revision is [95397797f681e817c3a7c6d6aa847b0401226ea6](https://github.com/lsd-cat/tstex/tree/95397797f681e817c3a7c6d6aa847b0401226ea6). The minimal TeX Live tree contains separately licensed files, predominantly LPPL, GPL-2, and Computer Modern font licenses. See the upstream [bundle notes](https://github.com/lsd-cat/tstex/blob/95397797f681e817c3a7c6d6aa847b0401226ea6/bundles/minimal/README.md) and individual package licenses. Review redistribution obligations before publishing the bundled artifact.
