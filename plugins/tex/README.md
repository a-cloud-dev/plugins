# TeX Editor

Create multi-file LaTeX projects directly under `Drive/TeX` from publication templates (Blank, Article, Two-Column Journal, Thesis) or open any `.tex` / `.ltx` file from Drive. Built 100% on a.cloud's Material 3 component library with an Overleaf-style split workspace.

## Features

- **Project File Tree**: Browse nested folders (`sections/`, `chapters/`), create `.tex`, `.bib`, `.sty`, `.cls`, `.bst`, or `.txt` files, rename/move or move to trash, choose the main compile root, and insert `\input{…}` directives with one click.
- **Document-Ordered Outline**: Navigate `\chapter`, `\section`, `\subsection`, and `\subsubsection` across every included project file in `\input{…}` reading order.
- **Fast Local PDF Compilation**: Warm persistent pdfTeX browser worker with bundled minimal TeX Live tree, optional **Auto-compile**, multi-file `\input{…}` resolution, continuous multi-page PDF.js preview, zoom controls, and 20-second safety timeout.
- **Structured Logs & Diagnostics**: Clickable error and warning cards with file/line badges, editor gutter markers, and a raw TeX output view.
- **Pro Source Editing**: LaTeX syntax highlighting, active-line gutter, Find & Replace (`Ctrl/Cmd+F`), Tab indentation, automatic `\begin{…}` → `\end{…}` closing, formatting shortcuts (`Ctrl/Cmd+B/I/M`), snippet menu, resizable split panes, and live word count.
- **Confirmed Exports**: Download the compiled PDF or hand off the current document to Overleaf after explicit host confirmation via the [documented Overleaf form](https://www.overleaf.com/devs).

## Build

Run `node plugins/tex/tools/build-engine.mjs` from the repository root before building the web plugin. The script requires `curl`, `tar`, and `esbuild`. It verifies pinned source archives and generates the embedded worker and compressed TeX tree in `target/latex`. No compiler network requests occur at runtime.

## Licenses

[tstex 0.1.0](https://github.com/lsd-cat/tstex) is GPL-3.0-or-later and derives from pdfTeX. The pinned source revision is [95397797f681e817c3a7c6d6aa847b0401226ea6](https://github.com/lsd-cat/tstex/tree/95397797f681e817c3a7c6d6aa847b0401226ea6). The minimal TeX Live tree contains separately licensed files, predominantly LPPL, GPL-2, and Computer Modern font licenses. See the upstream [bundle notes](https://github.com/lsd-cat/tstex/blob/95397797f681e817c3a7c6d6aa847b0401226ea6/bundles/minimal/README.md) and individual package licenses. Review redistribution obligations before publishing the bundled artifact.
