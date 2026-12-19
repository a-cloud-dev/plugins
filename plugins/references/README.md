# References

![References in Drive](docs/editor.png)

References opens .bib files in Drive as a searchable literature library. Select an entry to inspect its fields, copy a TeX citation, or edit its title, author and year. Add entries from the toolbar. Source mode exposes the complete file for advanced edits.

Structured edits replace only the affected source spans. Unrecognized fields, string definitions, comments and other entries remain in the file. Values displayed in the library are not expanded through BibTeX macros. Validation reports unclosed entries, missing keys or separators, duplicate keys and missing basic fields. Source mode can be used to resolve unsupported syntax.

The web editor uses the shared plugin SDK for loading and saving. The Rust WASM entry exposes the plugin status action. Build the web and WASM artifacts using the repository plugin build tooling.
