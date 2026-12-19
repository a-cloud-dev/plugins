# Sheets Editor (`.xlsx`)

Fast, self-contained **React + TypeScript + Rust WebAssembly** `.xlsx` spreadsheet plugin for a.cloud.

## Highlights

- **Package-preserving OOXML**: Reads `xl/workbook.xml`, `xl/sharedStrings.xml`, and every `xl/worksheets/sheet*.xml`, preserving workbook metadata on save.
- **Built-in formula engine**: Evaluates `=SUM`, `=AVERAGE`, `=MIN`, `=MAX`, `=COUNT`, cell ranges (`A1:C10`), and arithmetic expressions instantaneously at 60 FPS.
- **Multi-sheet tabs & formula bar**: Google-Sheets-style grid, keyboard navigation, and 1-Click install from `a-cloud-dev/registry`.
