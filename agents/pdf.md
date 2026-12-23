# PDF: the order to start

Decided by the owner: Adobe Acrobat is the model, the plugin is apart from `office`. Read with `CLAUDE.md`, `BRIEF.md`, `GO.md` and `office-engines.md`, which holds the measurements and decisions for the engine.

## What you build
One plugin `pdf` in `plugins/pdf`, branch `app/pdf`. Whoever knows Acrobat finds everything at once. Own name, logo, icons and words: nothing of Adobe is copied, neither code nor icons, texts or fonts. The former app in `originals/pdf-editor` is a source of code, not the measure.

## Engine
| What | Source | Commit |
| --- | --- | --- |
| pdfcraft | `github.com/storytold/pdfcraft` | `9744bd9cede1912687605f296463d94954346440` |
| craft-libs | `github.com/storytold/craft-libs` | `c7f3ca30aba60683533097983e3a3a18eace6348` |

- Take the engine crates, never the windows of the application. Stay on these commits.
- The view module (`PageRenderer` of `pdfcraft-render`, about 1.7 MB) draws from the first page on. The full engine loads with the first edit. No page pictures from a server.
- Build for speed as measured: `opt-level = 3` for engine and raster crates, `simd128`. Measure again, also with files that are not regular.
- The patch that leaves out `pdfcraft-sign`, and with it `rsa` (RUSTSEC-2023-0071), comes first. Proof: `cargo tree` of what ships shows no `rsa`. No advisory is silenced.
- Wrappers and build live in `kit/pdf/`, a Cargo workspace of its own. It is yours, like `plugins/pdf`. `kit/office/` belongs to office: read it, reuse the way it is built, change nothing.
- The engine runs in a worker of a `Surface`. JavaScript inside a PDF never runs, a PDF never loads anything from the network, and a link opens only after a click. A damaged file ends in a message, never in a frozen page or a lost file.
- Licence texts of the engine and of all it links go into the package.

## Arrangement
Check it against Adobe's public help for today's Acrobat before you draw, note the pages you read, and correct this table where it is wrong.

| Where | What |
| --- | --- |
| Head line | back, name, state of saving, undo, redo; search in the document; print, share |
| Below | All tools, Edit, Convert, Sign |
| Left | the panel of the chosen tool; "All tools" lists them with icon and word: edit, comment, organise pages, fill and sign, prepare a form, combine, export, compress, protect, redact, compare |
| Beside the page | a small upright bar: select, comment, highlight, draw, text, signature |
| Middle | the pages on grey, continuous scrolling |
| Right | a narrow rail that opens comments, bookmarks, page pictures, attachments |
| Bottom right | page number, zoom, fit width, fit page, turn |
| Phone | the page first, tools as a sheet from below |

A command that does nothing yet is left out, not shown.

## Order
1. `SCORECARD.md`: the functions of Acrobat by weight, from its public help, each worse, equal, better or missing, with proof.
2. A thin line through everything: choose a PDF, see it, highlight, save, open again, nothing lost. Push.
3. The frame as above. Push, with pictures at 375, 1024 and 1440, light and dark.
4. Daily: read, search, select and copy text, comments with answers, highlight, draw, fill forms, a drawn signature, organise pages (order, turn, delete, insert, extract), combine and split, print.
5. Weekly: edit text and pictures, create forms, compress, protect with a password, export, compare, bookmarks, stamps.
6. Redacting removes the content from the file, not only from sight: a test reads the saved bytes and finds nothing, neither in text, pictures, notes nor older versions inside the file. Until that test is green the tool is not offered.
7. Fidelity: open, save, compare. What the engine does not understand survives saving, or the person is told before the first save. Files are generated or publicly licensed, with their source.

Signing with a certificate and checking the signatures of others are a known gap. Say so in the score card. A file that carries a signature warns before a change makes it invalid.

| Measured on an optimised build | At most |
| --- | --- |
| First page seen, engine kept | 0.5 s |
| First page seen, engine not yet kept, 20 Mbit/s | 3 s |
| A page drawn while scrolling, text | 30 ms |
| Scrolling 1,000 pages | 60 frames a second, memory does not grow with every page |
| Search through 200 pages | first hit 200 ms |

## Not there yet, do not build around it
Opening a file from Files with your app, sharing, versions, renaming and downloading from inside your app, preview pictures in Files, uploads above 64 MiB, the shared fonts, writing together. Leave one place in your code for each. `files::autosave` refuses a file that changed meanwhile: show it and offer to keep a copy, never overwrite. Everything else you miss goes to `CORE-REQUESTS.md`.
Things and slots for other apps: collect wishes as the others do, for instance opening the PDF of a mail.
