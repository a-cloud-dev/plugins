# Graphviz Diagrams

![Graphviz Diagrams in Drive](docs/editor.png)

A Drive canvas editor for Graphviz DOT and GV files. Edit source alongside a live diagram, choose a layout engine, start from a template, and export the preview as PNG.

## Building

From the repository root, build the plugin web bundle with the workspace build command and compile the Rust backend to WebAssembly using the plugin SDK build process.

## Behavior

Graphviz runs locally through Viz.js. Preview SVG is displayed as an image, and PNG export uses the browser canvas. Saving uses the host editor's versioned save flow. The selected layout applies only to the current editor session.
