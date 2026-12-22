# Editor experience

## Document editor

Open a document from Files, identify its title and save status, edit and format text using the toolbar or menus, then return to Files with changes saved. Find and replace and keyboard shortcuts should be discoverable from the editor.

## Spreadsheet editor

Open a workbook from Files, navigate cells and sheets, enter values or formulas, discover formatting and function controls, and return to Files after saving. The active sheet and selected cell should remain clear.

## Presentation editor

Open a presentation from Files, select and edit slides, discover presentation controls, save changes and return to Files. Presenting should provide a clear way back to editing.

## PDF editor

Open a PDF from Files, navigate pages, discover available tools and save changes. Returning to Files should preserve edits and make save failures visible.

## Shared navigation

The header should make the file name, save status, file navigation and available actions understandable. Command discovery should expose available actions and shortcuts. Leaving with pending changes should use the existing save flow.

## Start from a template

Choose New → Template gallery from the current folder or the global create menu. Pick Document, Spreadsheet or Presentation and select a preview to create an editable copy. Blank starts from scratch. The quick actions in New still open a blank file in one step. The server uses the same folder permissions and duplicate naming rules for both paths.

The 24 original designs ship in English and German. The DOCX, XLSX and PPTX files in `server/resources/templates` contain fictional examples. The previews in `server/public/templates` are first-page renders of those files using LibreOffice and Poppler. No external template service or Google account is required.

Each deck uses a 16:9 a.cloud master with an Inter theme, indigo accents, a footer and slide numbers. The five layouts cover a title, section break, two columns, key figures and closing slide. Replace placeholder text directly. Font substitution depends on the viewer.
