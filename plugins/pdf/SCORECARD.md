# Score card: PDF against Adobe Acrobat

Ordered by weight. `helpx.adobe.com` refuses automated reading, so the steps of Acrobat come from other public pages of Adobe and from a public list of shortcuts, all named at the end. Where they give no number of steps, it says "not found". Our numbers were counted in a real a.cloud at 1440 × 900. "Tried" means: driven in a browser on 2026-12-23. "Test" names the file.

## Daily

| Function | Acrobat | PDF | Verdict | Proof |
| --- | --- | --- | --- | --- |
| Open and read, scroll without end | yes | first page 0.75 s after the click on a kept engine, page load included, also with 1,000 pages | equal | tried; not measured against Acrobat |
| Long files | not found | 500 pages: first page 0.5 to 0.6 s after the click, page load included; scrolling 16.7 ms for half of all frames, 18.5 ms for 95 %, 20.8 ms at worst; a jump far away is drawn after 63 ms. 1,000 pages: the same scrolling | equal | measured, 5 s of scrolling |
| Everything with the keyboard | keys for all areas, many to be switched on | from the list to a saved highlight and comment without a mouse: F6 goes from area to area, arrow keys and Enter mark, draw and place, F7 chooses text | equal | tried |
| Search | find bar and a list | list with context, all hits marked, 500 pages: first hit of a frequent word after 143 ms (goal 200); one that first stands 100 pages further on after 0.5 s; the whole file after 2.3 to 2.7 s, with a bar that shows how far | equal | tried, measured |
| Select and copy text | yes | yes, small bar at the chosen text | equal | tried |
| Highlight, underline, strike | tool, then drag; key U only after a setting | tool or key U, then drag; or drag first, then one click | better | tried, saved, opened again |
| Comments with answers, done, search | yes | yes; no mentions of people | worse | tried |
| Draw, shapes, text, stamps | yes, own stamps too | yes, also a stamp with own words or a picture, the last eight kept for their person | equal | tried: made, opened again, used, forgotten; `tests/suite/visits.rs` |
| Fill in forms | yes | text, ticks, choices, lists | equal | tried; `editor/tests/suite/forms.rs` |
| Drawn or typed signature | yes, kept for next time | yes, kept for next time if wanted, seen by its person only | equal | tried; `tests/suite/visits.rs` |
| Organise pages: turn, move, copy, delete, insert, extract | yes | yes, with one undo each | equal | tried; `sheets.rs` |
| Combine, split | yes, from many places | from Files or the computer, order can be changed, one undo each | equal | combining tried; `sheets.rs` |
| Print | yes, with many settings | all, this one or chosen pages, each on paper of its size, or two, four or a booklet on one sheet | equal | tried as a PDF printed by the browser: A4, four sides, two sheets as a booklet in the right order; no real paper; `surface/tests/imposing.test.ts` |
| Saving | by hand on the desktop | by itself after 1.5 s; from the 16th save of an hour on every few minutes, because the server refuses more (`CORE-REQUESTS.md`, 0), at once with Ctrl+S or when the tab is left; a change by somebody else is never overwritten | better | tried; `tests/suite/visits.rs`, `surface/tests/saving.test.ts`, `pace.test.ts` |

## Weekly

| Function | Acrobat | PDF | Verdict | Proof |
| --- | --- | --- | --- | --- |
| Edit text on the page | paragraphs flow | click twice and write: the paragraph flows on in one box, keeps its width and its alignment; font, size, colour, alignment. What is written is kept when the page scrolls away, on search and on leaving | equal | `paragraphs.rs`, `drafts.test.ts`; walked in the browser |
| Edit pictures | yes | add, move, size, turn, mirror, replace, delete | equal | tried; turning, deleting: `content.rs` |
| Links, crop, header, page numbers, watermark | yes, many settings | yes, fewer settings; running numbers with zeros (Bates) | worse | header, watermark, link tried; `content.rs` |
| Prepare a form | 5 clicks to a form with fields | 2 clicks to found fields, or draw them | better | tried |
| Compress | 4 clicks | 3 clicks, says how much it saves before anything is written | better | tried; `files.rs` |
| Protect with a password | yes | yes, also limits for others | equal | tried: set, opened again, asked for; `files.rs` |
| Export: Word, Excel, PowerPoint, web page, text, pictures | yes | yes; Excel has one sheet for each page, with numbers, percent and money to count on, 500 pages in 2.9 s; pictures for up to 30 pages | equal | Excel read with two other programs, pages on their side too: `surface/tests/tables.test.ts`, `workbook.test.ts`; pictures tried; Word and text: `files.rs` |
| Compare | only in the dearer editions | choose the older version, list and marks | equal | tried |
| Bookmarks | yes | read, add, name, move; made from headings | equal | tried |
| Attached files | yes | read, add, remove | equal | tried; `files.rs` |
| Properties of the file | yes | title, author, subject, keywords to change; pages, size, fonts to read; one click on the name or Ctrl+D | equal | tried |
| Open from Files, download, follow a link | not found | a double click in Files opens it, may be changed at once; Download in the head line; a link shows its address first | equal | tried |

## Rare, but it counts

| Function | Acrobat | PDF | Verdict | Proof |
| --- | --- | --- | --- | --- |
| What the engine does not know stays in the file | not found | 17 invented strange things (keys, kinds of comments, layers, structure, threads, data of other programs) survive a comment, a changed text, turning and moving pages | equal | `fidelity.rs` |
| Many opened files | not found | 10,000: listed in 6 ms, searched in 3 ms on the server (goal 100) | equal | measured, `tests/suite/visits.rs` |
| Faulty files | not found | cut off: opened, with a warning; no PDF at all: a message, the file is not touched; protected: asks for the password | equal | tried |
| Redact | the web edition writes a copy; at least 6 clicks | mark by drag, by word everywhere, or by kind; 4 clicks; always a copy, because Files keeps older versions | equal | tried to the end: the word is in no stream of the copy saved in Files, a second reader (pdftotext) does not find it either; `redaction.rs` unpacks every stream of the saved bytes: text, pictures, partly covered pictures, notes, details, older versions |
| Scripts inside a PDF | run | never run; the engine is built without them | better | `scripts.rs` |
| Recognise text in scans | yes | no | missing | |
| Certificate signatures, checking them | yes | known gap: "not checked" is what it says. A signed file says so on opening and asks before the first change, with "Work on a copy"; a comment only adds to the signed bytes | missing | question tried; `fidelity.rs` |
| Sharing, versions, review with others | yes | comes with the platform | missing | `CORE-REQUESTS.md` |
| For screen readers and keyboard | not found | every panel and dialog, light, dark and phone: no fault found by axe-core | equal | tried; not with a real screen reader |
| Accessibility check, preflight | yes | no | missing | |

## Clearly better

1. Nothing has to be saved, and nobody's change is overwritten.
2. Everything works in the browser at no extra price, comparing and redacting too, and the file never leaves the cloud.
3. The single keys work at once, and scripts in a file can never run.

## Pages read

experienceleague.adobe.com, document-cloud-learn/acrobat-learning: new workspace, redact, combine, organize, edit, comment, fill and sign, fillable forms, export, reduce, password, compare. adobe.com: learn/acrobat/web/redact-pdf, acrobat/hub/how-to/redact-pdf-on-pc, acrobat/how-to/compress-pdf, acrobat/how-to/pdf-file-password-permissions. teachucomp.com/acrobat-keyboard-shortcuts.
