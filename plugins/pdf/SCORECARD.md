# Score card: PDF against Adobe Acrobat

Ordered by weight. `helpx.adobe.com` refuses automated reading, so the steps of Acrobat come from other public pages of Adobe and from a public list of shortcuts, all named at the end. Where they give no number of steps, it says "not found". Our numbers were counted in a real a.cloud at 1440 × 900. "Tried" means: driven in a browser on 2026-12-23. "Test" names the file.

## Daily

| Function | Acrobat | PDF | Verdict | Proof |
| --- | --- | --- | --- | --- |
| Open and read, scroll without end | yes | first page 0.36 to 0.44 s after the click in the list, five runs with 500 pages (goal 0.5); 0.75 s when the whole browser page is loaded anew | equal | tried; not measured against Acrobat |
| Long files | not found | 500 pages: first page as above; scrolling 16.7 ms for half of all frames, 17.9 ms for 95 %, 22.7 ms at worst; first hit of a search 0.16 to 0.29 s. A jump far away is drawn after 92 ms. 1,000 pages: the same scrolling | equal | measured, 5 s of scrolling |
| Everything with the keyboard | keys for all areas, many to be switched on | the list, a file, a changed paragraph, "Saved": 25 keys and no mouse; Ctrl+Enter or Escape ends writing and keeps it, the focus goes back to the paragraph, Ctrl+Z takes it back. A highlight and a comment too: F6 goes from area to area, arrow keys and Enter mark, draw and place, F7 chooses text | equal | tried |
| Search | find bar and a list | list with context, all hits marked, 500 pages: first hit of a frequent word after 163, 222 and 286 ms in three runs (goal 200, set for 200 pages); one that first stands 100 pages further on after 0.5 s; the whole file after 2.3 to 2.7 s, with a bar that shows how far | equal | tried, measured |
| Select and copy text | yes | yes, small bar at the chosen text | equal | tried |
| Highlight, underline, strike | tool, then drag; key U only after a setting | tool or key U, then drag; or drag first, then one click | better | tried, saved, opened again |
| Comments with answers, done, search | yes | yes; no mentions of people | worse | tried |
| Draw, shapes, text, stamps | yes, own stamps too | yes, also a stamp with own words or a picture, the last eight kept for their person | equal | tried: made, opened again, used, forgotten; `tests/suite/visits.rs` |
| Fill in forms | yes; scripts of the form run | text, ticks, menus (also with words of one's own), lists with one or several answers. Sums, products and formulas work themselves out, amounts and dates read as the form wants them, without running a script. What does not fit is refused in words, with what belongs there. Fields with a script of their own stay as they are, and a notice names them | equal | tried in the browser, read again with `pdftotext`; `forms.rs`, `totals.rs`, `fields.test.tsx`; [picture](../../kit/pdf/docs/pictures/order-1200.webp) |
| Drawn or typed signature | yes, kept for next time | yes, kept for next time if wanted, seen by its person only | equal | tried; `tests/suite/visits.rs` |
| Organise pages: turn, move, copy, delete, insert, extract | yes | yes, with one undo each | equal | tried; `sheets.rs` |
| Combine, split | yes, from many places | from Files or the computer, order can be changed, one undo each | equal | tried, six pages split into three files; `sheets.rs` |
| Print | yes, with many settings | all, this one or chosen pages, each on paper of its size, or two, four or a booklet on one sheet | equal | tried as a PDF printed by the browser: A4, four sides, two sheets as a booklet in the right order; no real paper; `surface/tests/imposing.test.ts` |
| Saving | by hand on the desktop | by itself after 1.5 s, at once with Ctrl+S or with the arrow back; every other way out asks while something is not saved; a change by somebody else is never overwritten, it is taken in | better | tried; `tests/suite/visits.rs`, `surface/tests/saving.test.ts` |
| Two people change one file | comments of several people at once, yes; text at once: [Adobe's page](https://www.adobe.com/acrobat/hub/collaborative-document-editing.html) says yes, older answers in [its forum](https://community.adobe.com/questions-9/2-people-editing-the-same-pdf-live-in-real-time-1292576) say no, not tried | both write at once. What one saves is with the others about 2 s later, their own changes are put on top; comments, texts, links and form fields find their place again, also when pages were moved meanwhile. Faces show who has the file open, one per person, never your own. Only when both changed the same sentence or the same field, or one removed what the other changed, the second is asked and keeps everything as a copy with one click | equal | walked with two browsers; `editor/tests/suite/merge.rs` (12 cases), `surface/tests/together.test.ts`, `saving.test.ts` |

## Weekly

| Function | Acrobat | PDF | Verdict | Proof |
| --- | --- | --- | --- | --- |
| Edit text on the page | paragraphs flow | click twice and write: the paragraph flows on in one box, keeps its width and its alignment; font, size, colour, alignment. Raised and lowered signs (m², H₂O) stay where they are: of 200 changes in a row 199 kept the line in one piece, one left it in two boxes with the same look. Cells of a table are fields of their own: the neighbours stay, numbers set to the right keep their right edge. A link, its line and the place to click go along with the words. A longer list entry pushes the next ones down, as far as there is room, and closes up again; its rows stay indented behind the mark. Files from LibreOffice keep the gaps between their words. A paragraph that gets longer pushes the rest of the page down and never runs over the next one, as long as there is room on the page. Pictures, comments, fields and links below go along ([picture](../../kit/pdf/docs/pictures/pushed-1440.webp)). A cell that gets longer wraps within its column, its row grows as far as needed and closes up again when the text gets shorter; lines, frames, links and the text below go along, undone in one step ([picture](../../kit/pdf/docs/pictures/rows-1440.webp)). Pure numbers are never broken. In 451 random changes to three documents 9 left a field in two or joined it with its neighbour, no word was lost. Not good yet: nothing moves when a picture stands beside the end of the text, a locked field or comment lies below, in text of two columns where both go on below, or when the page is full; then the text runs over what is below, and text never flows on to the next page. What is written is kept when the page scrolls away, on search and on leaving | equal | `cells.rs`, `growing.rs`, `balance.rs`, `riders.rs`, `entries.rs`, `gaps.rs`, `links.rs`, `raised.rs`, `paragraphs.rs`, `drafts.test.ts`; walked in the browser |
| Edit a justified paragraph with several fonts | not found | words, fonts and column stay, the right edge stays even, and the paragraph stays one, also after eight changes in a row; one step back undoes one change. In some rows a few words keep their normal space, so the gaps are not all alike. If a row cannot be kept with the others, the text is written ragged | equal | files made by LibreOffice and by a browser, `kit/pdf/docs/examples/mixed-*.pdf`, `paragraphs.rs`; walked in the browser |
| Edit pictures | yes | add, move, size, turn, mirror, replace, delete | equal | tried; turning and deleting too; `content.rs` |
| Links, crop, header, page numbers, watermark | yes, many settings | links: added, moved, sized, changed, deleted; crop one page or all, and back; header with font, size, colour, margins, first number, running numbers with zeros (Bates), page made smaller for it; watermark of text or a picture, with strength, angle and place. The settings used last stand there again for the next file, without being named or saved; several sets can be saved under a name, chosen, written over and deleted, and they are there in every file. A picture used as a watermark is not kept in a set | equal | all tried; `content.rs`, `habits.rs`, `habits.test.ts`; walked in the browser |
| Prepare a form | 5 clicks to a form with fields | 2 clicks to found fields, or draw them | better | tried |
| Compress | 4 clicks | 3 clicks, says how much it saves before anything is written | better | tried; `files.rs` |
| Protect with a password | yes | yes, also limits for others | equal | tried: set, opened again, asked for, a wrong and the right password for changes, taken off; `files.rs`, `session.test.ts` |
| Export: Word, Excel, PowerPoint, web page, text, pictures | yes | yes, to Files or to the computer; Excel has one sheet for each page, with numbers, percent and money to count on, 500 pages in 2.9 s; pictures for up to 30 pages | equal | Excel read with two other programs, pages on their side too: `surface/tests/tables.test.ts`, `workbook.test.ts`; pictures tried; Word and PowerPoint read with python-docx and python-pptx: bold, italic, picture kept, a letter of another font is not; web page, RTF, Markdown and text made and looked into; `files.rs` |
| Compare | only in the dearer editions | choose the older version, list and marks | equal | tried |
| Bookmarks | yes | read, add, name, move; made from headings | equal | tried |
| Attached files | yes | read, add, remove, download any kind | equal | tried, a file came back byte for byte; `files.rs` |
| Properties of the file | yes | title, author, subject, keywords to change; pages, size, fonts to read; one click on the name or Ctrl+D | equal | tried |
| Open from Files, download, follow a link | not found | a double click in Files opens it, may be changed at once; the picker offers PDF only and asks "Open and allow changes" or "Only read"; Download in the head line; a link shows its address first | equal | tried |

## Rare, but it counts

| Function | Acrobat | PDF | Verdict | Proof |
| --- | --- | --- | --- | --- |
| What the engine does not know stays in the file | not found | 17 invented strange things (keys, kinds of comments, layers, structure, threads, data of other programs) survive a comment, a changed text, turning and moving pages | equal | `fidelity.rs` |
| Many opened files | not found | 10,000: listed in 6 ms, searched in 3 ms on the server (goal 100) | equal | measured, `tests/suite/visits.rs` |
| Faulty files | not found | cut off: opened, with a warning; no PDF at all: a message, the file is not touched; protected: asks for the password | equal | tried |
| Redact | the web edition writes a copy; at least 6 clicks | mark by drag, by word everywhere, or by kind; 4 clicks; always a copy, because Files keeps older versions | equal | tried to the end: the word is in no stream of the copy saved in Files, a second reader (pdftotext) does not find it either; `redaction.rs` unpacks every stream of the saved bytes: text, pictures, partly covered pictures, notes, details, older versions |
| Scripts inside a PDF | run | never run; the engine is built without them | better | `scripts.rs` |
| Recognise text in scans | choose the tool, the pages and the language, start | two clicks: tool, button. The scans are found by themselves, German and English are both read without asking, French, Italian, Portuguese and Spanish are chosen once and stay chosen, up to three pages at once (twelve full pages in 16 s on 4 cores), page by page with progress and stop; what was read stays. Pages on their side or head are put upright, leaning ones are read straight, shadow and noise are cleaned for the reading. Invented letters at 150 and 300 dpi: every word right in both languages; at 100 dpi with shadow and heavy noise about 81 % German, 88 % English. The other four at 150 and 300 dpi: 99 to 100 %. Nothing leaves the browser. A search without a hit on a page without text offers it. The words lie invisible on the picture: search, mark, copy, undo in one step. Not there: further languages, straightening the picture itself, changing the letters in the picture | better, narrower in languages | `scans.rs`, `scans.test.ts`, `clean.test.ts`; [1440](../../kit/pdf/docs/pictures/scan-1440.webp), [375](../../kit/pdf/docs/pictures/scan-375-dark.webp) |
| Certificate signatures, checking them | yes | whether the signed content is still the same is calculated in the browser with the key in the certificate (RSA, RSA-PSS and elliptic curves with SHA-256 to 512); a tampered file says so at once, without a click. Who the person is stays not checked, and it says so. Shown is also what the file says about itself: who signed, whose certificate it is, time, reason, place, whether something was added after it, or whether the signed part is given in an odd way; 1 click from the notice, or a click on the signature. Asks before the first change, with "Work on a copy"; a comment only adds to the signed bytes. Known gaps: whether the certificate is to be trusted, time stamps, old kinds with SHA-1 ("could not be checked"), signing with a certificate | worse | read the same as `pdfsig` in an invented file; `signatures.test.ts`, `unchanged.test.ts`: nine kinds made with OpenSSL, each also with a changed amount, and one with a digest forged to fit; `fidelity.rs`; [1440](../../kit/pdf/docs/pictures/signed-1440.webp), [375](../../kit/pdf/docs/pictures/signed-375-dark.webp), [tampered](../../kit/pdf/docs/pictures/tampered-1440.webp) |
| Share, older versions | yes | in the bar of the open file, drawn by a.cloud: people, groups and links, one click; versions two clicks | equal | tried, sharing opened from the bar |
| Review with others | invitations, mentions, reminders | comments of everyone in the shared file, no mentions | worse | `CORE-REQUESTS.md` 3 |
| For screen readers and keyboard | not found | every panel and dialog, light, dark and phone: no fault found by axe-core | equal | tried; not with a real screen reader |
| Accessibility check | full check with 32 points, a report | the same 32 points in 0.3 s, 0.8 s for 500 pages; what can be mended is mended in the list: marking up, language, title, Tab order, fields, bookmarks, descriptions of pictures. The report is one page in German or English with every point and its pages, 1 click, to Files or this computer ([picture](../../kit/pdf/docs/pictures/report-900.webp)). No editing of single tags | equal | tried; `access.rs`, `rules.test.ts`, `report.test.ts` |
| PDF/A for archives | yes, several kinds | Export, PDF/A-2b, 2 clicks. Old files that only name Helvetica, Arial, Times, Courier or ZapfDingbats get free fonts of the same measure put in; €, @, « and » may take slightly more room. If something else is in the way no file is made, and the reasons are named, such as another font that is missing. Attached files have to go first | equal | veraPDF 1.30.4 finds no fault in three invented files; `archive.rs`, `archive.test.ts` |
| PDF/X for printers, checks and repairs of one's own | yes | no | missing | |

## Ten things that disappoint someone who comes from Acrobat

Walked on server `5aec211c`. What is mended was tried in the browser.

| | What | Now |
| --- | --- | --- |
| 1 | A double click chose no word, three clicks no line | mended; tried, `under.test.ts` |
| 2 | The right mouse button did nothing | a menu for text, comment, link or page, also with Shift+F10 |
| 3 | No two pages side by side | two pages, also with the first one alone; turning goes pair by pair; `layout.test.ts` |
| 4 | No reading view | Ctrl+H hides all tools, Escape brings them and the zoom back |
| 5 | Two fingers made all of a.cloud larger, not the page | the page grows, tried at 375 px |
| 6 | An export could only go to Files | also to the computer, since the new pair |
| 7 | Arrow keys left and right did not turn pages | they do when the page fits the width |
| 8 | No full screen (Ctrl+L) | open: the frame does not allow it, `CORE-REQUESTS.md` 2 |
| 9 | Zoom with the wheel went to the middle, not to the pointer | the place under the pointer or between two fingers stays; measured within 0.4 % of the page |
| 10 | Comments could only be sorted by page | by page, date, person or kind; `sorting.test.ts` |

## Clearly better

1. Nothing has to be saved, and nobody's change is overwritten.
2. Everything works in the browser at no extra price, comparing and redacting too, and the file never leaves the cloud.
3. The single keys work at once, and scripts in a file can never run.

## Pages read

experienceleague.adobe.com, document-cloud-learn/acrobat-learning: new workspace, redact, combine, organize, edit, comment, fill and sign, fillable forms, export, reduce, password, compare. adobe.com: learn/acrobat/web/redact-pdf, acrobat/hub/how-to/redact-pdf-on-pc, acrobat/how-to/compress-pdf, acrobat/how-to/pdf-file-password-permissions. teachucomp.com/acrobat-keyboard-shortcuts.
