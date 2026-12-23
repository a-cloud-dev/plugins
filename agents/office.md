# Office suite: the order to start

Decided by the owner on 2026-12-23: Microsoft Word, Excel and PowerPoint are the model, the libraries of `github.com/storytold` are the engine. Read with `BRIEF.md` and `GO.md`; `office-pdf.md` holds the older decisions (one plugin `office`, PDF apart).

## What you build
One plugin `office` in `plugins/office`, branch `app/office`, with documents, sheets and slides. Layout, order of commands, dialogs, shortcuts and habits follow Microsoft Office, so that somebody who knows it finds everything at once: the title bar with name and state of saving, the ribbon with the tabs of the original (Home, Insert, Layout, References, Review, View; Formulas and Data; Design, Transitions, Animations, Slide Show), tabs that appear for a chosen picture, table or chart, ruler, formula bar, sheet tabs, slide list, notes, status bar with zoom and counts. Own name, own logo, own icons, own words: nothing of Microsoft is copied, neither code nor icons, texts, templates or fonts. The model is public documentation and the ISO 29500 standard.

**`office-layout.md` beside this file says tab by tab and group by group where everything stands. It is binding.**

## Engines
| App | Library | Commit |
| --- | --- | --- |
| Documents | wordcraft | `0d2bc699200f023be3fed56ebb86c69a76cd4d50` |
| Sheets | gridcraft, model, calculation and XLSX; the plugin draws the grid | `d7a994a35de978f65b665c9e8f7a1f7e03bbe370` |
| Slides | deckcraft | `92476e1c4eb05a5f6a1424f7d1fd01b460ee9114` |
| Shared | craft-libs | `c7f3ca30aba60683533097983e3a3a18eace6348` |

- They are applications as well. Take the engine crates (model, layout, drawing, formats), never their windows or their look.
- `office-engines.md` beside this file has the measurements, the build that makes them fast and which functions the wrappers need. It was measured on generated files only, so check the sizes and times you rely on.
- Stay on these commits. A newer one is its own commit with a measurement before and after, and only if a function or a fault needs it.
- Keep the licence texts of the engines and of all they link in the package. No ignored advisory; what `cargo deny` or `cargo audit` reports is written down, not silenced.
- Wrappers and build live in `kit/office/` at the top of the repository, a Cargo workspace of its own. That folder is yours, an exception to rule 1 in `GO.md`; the PDF plugin will use parts of it. Everything else outside `plugins/office` stays untouched, also the old `docs-editor`, `sheets-editor` and `slides-editor`: the lead session removes them.
- The engine runs in a worker of a `Surface` (see `guide/` of the SDK and `docs/platform-2/pages.md` of a.cloud: `fetch` the script, start it from a `blob:` address). It loads only when a file of its kind is opened. A file is untrusted: opening a damaged one ends in a message, never in a frozen page or a lost file.

## Order
1. `SCORECARD.md`: the functions of Word, Excel and PowerPoint by weight, from the public documentation of Microsoft, each worse, equal or better, with proof. Daily functions first.
2. One thin line through everything, documents first: choose a DOCX, see it, type, save by `files::autosave`, open again, nothing lost. Then the same for XLSX and PPTX. Push after each.
3. The frame of the suite, common to all three: ribbon, status bar, dialogs, commands, shortcuts, undo, zoom, phone, as in `office-layout.md`. Build it as soon as the thin line for DOCX stands, before XLSX and PPTX, so that all three are born in the right arrangement.
4. The daily functions of each app by weight.
5. Fidelity: open, save, compare. What the engine does not understand must survive saving; if it cannot, the person is told before the first save. Test files are generated or publicly licensed with their source noted.
6. The hill climbing loop of `office-pdf.md`, against the numbers below.

| Measured on an optimised build | At most |
| --- | --- |
| Key to drawn, 200 pages | 30 ms |
| Scrolling | 60 frames a second |
| Editing a cell with 20,000 rows, recalculated and drawn | 50 ms |
| First page seen, engine not yet kept, 20 Mbit/s | 3 s, and something useful to see before |
| First page seen, engine kept | 0.5 s |

## Not there yet, do not build around it
Sharing, versions, renaming and downloading from inside your app; preview pictures in Files; opening a file from Files with your app and three entries in the launcher; uploads above 64 MiB; the shared fonts of the cloud (until then the ones in the engine); writing together. All are being built. Leave one place in your code for each, and put anything else you miss into `CORE-REQUESTS.md`.
Several people in one file: until the live channel is connected, `files::autosave` refuses a file that changed meanwhile (status 409). Show that plainly and offer to keep a copy, never overwrite.
