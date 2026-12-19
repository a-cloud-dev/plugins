# TeX

![TeX in Drive](docs/editor.png)

Open .tex and .ltx files from Drive to edit LaTeX source with a local split preview. Switch between source, split and preview, navigate section headings, insert snippets and save through the host editor.

The preview renders basic headings, text emphasis and math using bundled KaTeX. It is an approximation and does not compile LaTeX, resolve references, load packages or read other project files. Use a LaTeX installation for final typesetting.

The Overleaf action hands the current source to Overleaf only after the user initiates and confirms the external handoff. The source is sent to Overleaf to create a project. Related files are not included. The integration uses the [documented Overleaf form](https://www.overleaf.com/devs).

The web build bundles KaTeX and its fonts. No remote resources are needed for the local preview.
