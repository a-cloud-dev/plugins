# TeX Editor

Open .tex and .ltx files from Drive to edit LaTeX source. The editor provides syntax highlighting, a section outline, snippets, a quick KaTeX preview and local PDF compilation.

Compile PDF runs pdfTeX in a disposable browser worker using the bundled minimal TeX Live tree. Compilation stops after 20 seconds. The compiler has no shell access. Only the current file is supplied, so documents that require other project files or packages outside the minimal tree may fail. Open the compile log for diagnostics. PDF export uses the last successful compilation and is disabled after edits until recompilation.

The Overleaf action sends the current source to Overleaf after the host confirms the external handoff. Other files are excluded. The integration uses the [documented Overleaf form](https://www.overleaf.com/devs).

## Build

Run `node plugins/tex/tools/build-engine.mjs` from the repository root before building the web plugin. The script requires curl, tar and esbuild. It verifies pinned source archives and generates the embedded worker and compressed TeX tree in `target/latex`. The web build includes these generated files. No compiler network requests occur at runtime.

## Licenses

[tstex 0.1.0](https://github.com/lsd-cat/tstex) is GPL-3.0-or-later and derives from pdfTeX. The pinned source revision is [95397797f681e817c3a7c6d6aa847b0401226ea6](https://github.com/lsd-cat/tstex/tree/95397797f681e817c3a7c6d6aa847b0401226ea6). The build script downloads the corresponding source archive and npm distribution. The minimal TeX Live tree contains separately licensed files, predominantly LPPL, GPL-2 and Computer Modern font licenses. See the upstream [bundle notes](https://github.com/lsd-cat/tstex/blob/95397797f681e817c3a7c6d6aa847b0401226ea6/bundles/minimal/README.md) and individual package licenses. Review redistribution obligations before publishing the bundled artifact.
