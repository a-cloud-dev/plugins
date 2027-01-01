# Documents: status

Branch `app/documents`, folder `plugins/documents`. Written 2027-01-01. **Your points 1 to 5 on `672dc9cf` and the small ones are mended, see right below. `main` is merged as of `ba901c50`. Please read once more.** No new functions since then. Built and not yet released: workflows (4), fields, tags in tags and links (5), search (6), work on the pages (7), archive number (8), notes, history, deadlines, taking out and download (9). Filing (1) shows its proposals; nothing is moved until need 7 is there. The tools for assistants are built and switched off.

## Your points on 672dc9cf

| | |
|---|---|
| ![What would not come along is named first](documents/pages-loses.webp) | <img src="documents/pages-loses-phone-dark.webp" width="260" alt="The same on a phone, dark"> |

| | Now | Test |
|---|---|---|
| 1 | `main` is merged. The code of the first release was already here in a later form, compared line by line, so my side stayed in the files that conflicted. Outside `plugins/documents` and `agents` nothing differs from `main`. | the tests of both |
| 2 | Enclosed files and `AF` go with the first page, also when files are joined. What would not come along is named, and nothing is saved before a yes: signature, enclosed files (also those pinned to a page), bookmarks. | `invoice.pdf`, made in the shape of ZUGFeRD, in the reader and through the server |
| 3 | A page that shares pictures, patterns, forms, layers, masks or drawn fonts with a page that is left out keeps only what it uses, also inside forms. | `pictured.pdf`: three pages, one list of pictures, each part searched for the pictures of the others |
| 4 | Tags, values, notes, history, lists for programs are read in pieces. All notes of a document: 100,000 bytes together. A table: 8 MB of notes and values, otherwise the page says so. | 2,000 documents with three tags each; eight documents full of long notes. Both failed on the old code |
| 5 | `archive`, `marks`, `slot` with its values, `past`, `desk`, `filing` and the prepared downloads go with the person. | your test that walks every table |

**Small ones:** removing a password asks first when a signature would be lost. Notes and deadlines for several documents leave out those in a closed folder; tested.

**Other than you might expect:**
- Ordinary fonts are not sorted out under 3: a font only a removed page used can stay when both pages had it in their list. It can tell which letters that page used, no words.
- A file that was cut is no longer a formal ZUGFeRD or PDF/A file, because the description of the whole file (XMP) does not come along. Its XML does. It stands in `docs/limits.md`.
- Programs get about the first 2,000 letters of notes in a list, and all of them with the document.

**Two faults of my own, found in the real cloud.** My first cure for 3 went over the computing limit: one page out of a book of 500 ended in an error. Now only pages that share something are looked through. Removing a page from it took 0.58 s, splitting it in two 0.48 s, a page out of 500 dense pages with a shared logo 0.36 s (once each, a.cloud 0.8.4). The second: on "Edit pages" a key worked on the page last used, not on the one with the focus, when something else than the arrow keys had moved the focus.

**Measured outside the cloud,** computing steps of 1,000 million: 314 for a page out of the book of 29 MB, 398 in 50 parts, 795 for 500 dense pages with a logo. 1,406, too much, for 500 pages that share one list of 500 pictures: that ends in an error and saves nothing. Opening alone takes 488 there.

**Checked:** 185 pages taken out of 81 PDFs one by one look the same point for point as in the original (poppler, 50 dpi). `./build.sh test documents`; the suite with the assistants 140, 56 tests of the reader, 88 of page and surface, clippy with the assistants. By hand in the real cloud: the question at 1440 and, dark, at 390 px. The server part is 8,133,382 bytes, 255,226 are left.

**Not checked:** a real electronic invoice from a shop or a tax program, and a program that checks them; a file with a password and a signature at once in the real cloud (only the page test); the message for too many notes by eye; English by eye.

**Never read by a second reader:** everything since `672dc9cf`, above all `reader/src/pdf/bound/{attached,shared,used}.rs`, `src/pieces.rs` and `src/bind/{plan,give}.rs`. Of what was there before I only know what you wrote about. You name no findings, and I have no sign of a second reading, for: the search (`src/search`), the workflows (`src/rules`), the finding of labels (`reader/src/reading/{eyes,codes}.rs`), the page and surface code of steps 4 to 9, and the tools for assistants. Nobody but me has looked at the migrations 0009 to 0014 as far as I know; after a release they cannot be changed, so they are the most important to read.

## Notes, history, deadlines, taking out, download (9)

| | |
|---|---|
| ![Notes and history of a document](documents/kept-story.webp) | ![520 documents are put together for the download](documents/kept-export.webp) |
| ![Taken out, with a way back](documents/kept-away.webp) | ![What can be done with a document, on a phone, dark](documents/kept-phone-dark.webp) |

- **Notes:** several per document, up to 5,000 letters each, changed and deleted. The search finds them, `notiz:` only them.
- **History:** who changed what, from what to what: the person, a rule, a program, an assistant, an undo, or a label on the paper. It begins with this version. Proposals are not in it.
- **Deadlines:** a day, a reminder 0 to 30 days before at 8 in the morning and again on the day, until it is done. More than three at once are one notice. `frist:` in the search, a list of its own, a column in the table.
- **Taking out, with a way back:** the document leaves lists, counts, search, reminders and programs, and keeps all its fields. The file stays in Files. It stays out when its folder is read again. The file itself goes to the trash with the button of the cloud, one at a time.
- **Several at once:** now also date, amount, number, taking a tag away, deadline, note, download, taking out. An empty value is refused, and changes can be undone.
- **Download:** the chosen ones or all that were found, up to 2,000 documents and 200 MB, as a zip with the files and a table, or only the table. The table opens in German and English spreadsheets, and a text that begins like a formula is made harmless.
- **For programs:** notes, history and the bin of paperless-ngx work. Deleting there means taking out; emptying the bin is refused. **For assistants** (still off): `documents_due` and `note_on_document`.
- "Deadlines" and "Taken out" are in the side bar only when there are some.

**Privacy.** Tests: another person who sees the same file sees none of my notes, history, deadlines or what I took out, and cannot change them or use the parts of my download. A folder taken away hides notes and history at once, no reminder names its files, and they do not get into a download, not even between putting together and saving.

**A fault of (8), mended.** Pages like noisy pictures gave the search for labels so many false corners that a.cloud stopped the reading part. The page was given up after three tries, and reading of everything else waited longer each time. Now a cheap look comes first, and at most 24 places are tried. One such page went from about 1.4 s to 0.03 s natively; still 72 of 72 test labels are read. A test holds it. The first release branch does not have (8).

**Also better:** books with very dense pages were tried eight pages at a time, failed, and were then read one by one, about 6 s a page. The app now looks at how much text the page before had: the last 47 pages of a book of 498 took about 10 s.

**Measured** in the real a.cloud 0.8.4, once or twice each: 520 documents, 122 MB, are put together in 4.5 to 10.4 s and saved in 1.3 to 1.5 s, all 520 files whole. Only the table: 0.5 s. A page of the list takes about 0.2 s as before.

**How.** A request may open 64 files, so the page has larger downloads put together in parts of 60 and shows how far it is; then one more press saves. Migration `0014`. The server part is built smaller (`opt-level = "z"`, the parts for pictures and PDFs stay fast): 8,022,291 bytes, 366,317 are left. Before that it was 8,321,527, so room is getting short; seven scans and a book had the same text with both.

**Checked:** `./build.sh test documents`; the suite with the assistants 135, 53 tests of the reader, 88 of page and surface, clippy with the assistants. By hand in the real cloud: note, deadline, the notice of a reminder, history, taking out and back, undo, both downloads, light and dark, 390 px.

**Not checked:** sending a file to the trash from here (the button is the one of the cloud), a reminder on a real morning (I moved its time), summer time, the table in a real spreadsheet, real programs with notes and the bin, English by eye.

**Known gaps:** no archive numbers and no links for several at once. A deadline is not proposed from the text. If the page is closed while files are put together, it starts again; what is left is deleted after an hour.

## Archive number (8)

| | |
|---|---|
| ![Letters, labels and switching off](documents/archive-switch.webp) | ![Printing labels](documents/archive-labels.webp) |
| ![The number on the paper is offered](documents/archive-number.webp) | ![On a phone, dark](documents/archive-phone-dark.webp) |

- **Hidden until switched on**, by each person for themselves, under "Add". Off again: numbers stay remembered, nothing is shown.
- **Labels:** three common A4 sheets (189, 65 and 24 per sheet) with a QR code and the number, `ASN00012` as with paperless-ngx, so labels already on paper keep working. The letters can be changed. One may start in the middle of a sheet; the page goes on after the last printed number.
- **Recognised while reading**, on the server: scans, photos, and the first page of scans that already have text. The document gets the number by itself if it is free. A number set or removed by hand is never changed again; the one on the paper is then offered.
- **In the details:** type it, take the next one, or take over the one on the paper. **In the table** a column. **In the search** `archiv:12`, `archiv:>100`, `archiv:5..9`, `archiv:leer`, or just `ASN00012`.
- **For programs:** `archive_serial_number` is read, set and filtered, also with an upload; `next_asn` answers.

**Privacy.** Numbers belong to one person. A new number from a label is only given after Files said the person may still see the file. Tests: another person sees no number of mine and cannot set one; a folder taken away gives no numbers any more.

**How.** `rqrr` 0.11 (MIT or Apache-2.0, and ISC) decodes. Its own search for codes found only 21 of 72 test pages, so finding the code on the page is our own code (`reader/src/reading/{eyes,codes}.rs`). Migration `0013`.

**Measured:** 72 of 72 pages made by me are read right (labels of 8 and 16 mm; 150, 200 and 300 dpi; straight, crooked, upside down; blurred, noisy, JPEG), about 11 to 16 ms a page natively. The step that sharpens the picture was tuned on the same 72 pages, so this is no independent number. A sheet of 189 labels, printed to PDF by Chromium, is exactly one A4 page, and 189 of 189 codes are read from their places. In the real a.cloud 0.8.4 two labelled scans, one of them with text, had their numbers within 12 seconds.

**Checked:** `./build.sh test documents`; the suite with the assistants 115, 50 tests of the reader, 80 of page and surface, clippy with the assistants. The server part is 7,996,557 bytes, 392,051 are left. By hand in the real cloud: switching on, uploading labelled scans, a taken number, removing it, taking it over from the paper, the preview of the labels, light and dark, 390 px. The print itself was checked from the same page and styles outside the cloud; the button "Print" only by a test.

**Not checked:** a real printer, real label sheets, real scans of labels, English by eye.

**Known gaps:** only QR codes, no bar codes, for numbers. Documents read before this version do not show their label, and there is no button to read them again; their number is typed by hand. No setting to shift the print. Piles are not split at labels. The tools for assistants do not name the number.

## Work on the pages (7)

| | |
|---|---|
| ![A pile from the scanner, split at separator sheets and empty pages](documents/pages-split.webp) | ![Removing a password, dark](documents/pages-password-dark.webp) |
| ![A signed document asks first, dark](documents/pages-signed-dark.webp) | ![On a phone, dark](documents/pages-phone-dark.webp) |

- **What it does:** turn, move, remove, split, join, remove a password. "Edit pages" in the details, "Join" for several chosen documents. By mouse, finger and keyboard, with undo.
- **Nothing without a press:** the page says first which file gets a new version, which files are new and how many pages go. The version before stays in Files. Added documents stay as they are.
- **Splitting by itself:** at sheets with the code `PATCHT` (Code 128, Code 39 or QR) or at empty pages. It only proposes; the person sees the result and saves. The codes are read in the browser.
- **Signed files** ask first, because the signature is gone afterwards. **Files whose author locked changes** are refused. A **password** is used once and neither kept nor logged.
- **For programs** changing pages stays refused: there is no press by a person.

**How.** I looked at the PDF app first: its editor is 24 MB, and `lopdf` would have added 722 KB to the server part. So the reader has a small binder of its own that copies pages unchanged. I need no shared part from you. New in the browser: `@zxing/library` 0.23.0 (Apache-2.0, about 110 KB); npm warns that it wants Node 24, with 22 everything built and ran.

**Limits.** 500 pages per file, 50 files, 20 documents at once, 30 MB per file and 34 MB together. A request may use 64 MB of memory and a fixed number of computing steps; the first version went over both with 500 pages and ended in an error, so it now writes piece by piece.

**Measured** in the real a.cloud 0.8.4, once each: 500 pages of 24 MB open in 1.1 to 1.3 s and are saved in 0.5 s, 498 pages from two files (29 MB together) also in 0.5 s. 40 of 40 PDFs copied whole look the same point for point and have the same text (poppler, 60 dpi); 28 of 28 sample pages for codes and empty pages were judged right, all made by me.

**Checked:** `./build.sh test documents`; the suite with the assistants 110, 48 tests of the reader, 74 of page and surface, clippy. The server part is 7,752,366 bytes, 636,242 are left. By hand in the real cloud: turning, moving, undo, dragging, removing, splitting, joining, wrong and right password, locked and signed files, light and dark, 390 px. A second account gets the same "not found" for my document as for one that does not exist.

**Not checked:** real scans with printed separator sheets, a real phone, saving into another folder when the own one is read-only (tests only), English by eye.

**Known gaps:** the outline and the inner structure for screen readers are dropped when pages are left out, page names (i, ii, iii) always. Fields of the same name in joined forms are not renamed. Passwords with umlauts in old PDFs may not fit.

## Better search (6)

| | |
|---|---|
| ![Suggestions while typing](documents/search-suggest.webp) | ![Similar documents beside one](documents/search-alike.webp) |
| ![How to search, dark](documents/search-hints-dark.webp) | ![Two fields of one's own, one of them empty](documents/search-own.webp) |

- **Words:** `oder`/`or`, `-` or `NICHT`/`NOT`, exact words in quotes, brackets. Nothing typed is ever an error: what makes no sense is looked for as a word. A plain list of words means what it meant before.
- **Fields:** sender, kind, tag, date, amount, number, folder, file, text, added and every field of one's own, by German or English names: `absender:Stadtwerke`, `datum:03.2025`, `betrag:>100`, `"Gehört zu":leer`. Dates and amounts take one value, `>`, `<` or `a..b`.
- **Nothing there:** `leer`/`empty` for the fields; "without a sender", "kind" and "tag" in the filters.
- **Several own fields at once** in the filter, five at most, each may be "is empty". Migration `0012` moves saved views to it.
- **Suggestions while typing:** senders, kinds, tags, fields, choices, and words from up to 40 of the person's own documents, written as they stand there.
- **Similar documents** on a press in the details, eight at most: rare words, long numbers in common, same sender and kind first.
- **The same words everywhere:** rules, saved views, the tools for assistants and `query` of the programs. For programs `more_like_id` works now; `custom_field_query` is still refused.
- **Hidden until needed:** the explanation is offered when nothing was found, or by typing its name into the search.

At most 12 words and fields count; the page says when there were more (before, words after the eighth were left out silently).

**Privacy.** Files are asked with `files::still` before a word or a similar document is shown. Tests: another person gets no sender, own field or word of mine; a document both had is gone from both as soon as the right is taken away.

**Measured** in the real a.cloud 0.8.4, 508 documents, half a processor, in the browser: a search 0.21 to 0.31 s, suggestions 0.03 to 0.07 s, similar documents 0.06 to 0.10 s.

**Checked:** `./build.sh test documents`; the suite with the assistants 103, 56 page tests, clippy. The server part is 7,462,091 bytes, 0.93 MB are left. By hand in the real cloud: typing and taking a suggestion with the keyboard, six kinds of search, similar documents of three letters, two own fields, German and English, light and dark; on 390 px the filters. The change of saved views was run on two examples in PostgreSQL.

**Not checked:** suggestions on a phone, thousands of documents, how good "similar" is with real letters (the invented ones share most of their words), a second account in the real cloud (tests only).

## On a.cloud 0.8.4: languages, all my PDFs, asking for many files at once

| | |
|---|---|
| ![First start](documents/reach-start.webp) | ![The question of the cloud](documents/reach-question.webp) |
| ![The PDFs outside the chosen folders](documents/reach-list.webp) | <img src="documents/reach-phone.webp" width="240" alt="The question on a phone, dark"> |

**The package grows, please look:** eight language models now lie in the package, 25 MB unpacked, about 12 MB packed; the whole package is now 18.0 MB. They are fetched from tessdata_fast 4.1.0 with checksums and are not in git. In return the German one is no longer inside the server part: it is 7,392,187 bytes, 1.00 MB are left of the 8 MiB.

- **Languages of scans** are settings of the administrator for the whole server, as the owner wished: French, Italian, Spanish, Portuguese, Dutch, Polish, Turkish. All are off; German with English is always there. With several, each is tried on the four widest lines of a page and the two surest on twelve, and the surest reads the page. Scans read before are offered to be read again, by the person, with one press.
- **All my PDFs:** the main button at the first start, later under "Add". The cloud asks, the app begins only after "Allow". A PDF that also lies in a chosen folder stays with the folder and is there once. If the administrator switched this off, nothing of it is seen.
- **Taken back:** nothing is shown from that moment on, the words are erased, notes stay hidden and come back with a new permission.
- **`files::still`** replaces one call per file in the list, the text, own fields, links, notices and for programs. Only where a file is missing does the app ask what happened to it.

**From your reading of 06c3b167:** the 365 days do not run for a person who may open none of their chosen folders and has given no permission for all PDFs; folder numbers are read in pages; a closed folder is looked at again within an hour. If a rule closes only a folder *inside* a chosen one, it cannot be told from a deleted one; it comes back with the next daily walk or an event.

**Mended on the way:** a coloured scan packed as letters (ASCII85, as some programs write it) went over the limit for one step and was named as not read. It is now unpacked row by row like the others. The ready branch has the same code, so I expect the fault there too; I did not try it there.

**Measured.** 69 invented letters at 200 dpi with noise, words read right: German alone 95.1 %, now chosen by sureness 97.3 %, best possible 98.1 %. (Computed from one recorded run; French, Italian, Spanish, Dutch, Polish and German are in it, Portuguese and Turkish are not.) One German letter loses more than one point when all are on. In the real a.cloud at half a processor: about 2.5 s for a page with one language, 6 s with all eight; the server took 596 MiB with all eight, 340 to 385 MiB in an earlier look.

**Checked in the real a.cloud 0.8.4** with a second account: the question, two PDFs outside the chosen folder found, preview and details by the permission, a deleted PDF gone at once without a word left, permission taken back: gone at once, no word left. First start at 1440 light and 390 dark, the question with the keyboard. In tests: another person learns nothing, a file no longer shared is not even counted, a PDF is there once, notes come back.

**Not checked:** the permission with files of others in the real cloud (tests only), thousands of PDFs by permission, "switched off by the administrator" in the real cloud, an account that is disabled, opening such a PDF in the PDF app.

**A question:** a person took the folder "Post" back under "Files in apps". The app still showed it, because the same folder was given by its owner too and the person may open it. No rights are broken, but the page says "No app has a file of yours". Is that meant?

## Your points 1 to 8 on 30188583

All eight are mended on `app/documents-ready` (commit `06c3b167`) and here. Each has a test that failed on the old state for the reason you gave; the two exceptions are named below. Most are in `tests/suite/kept.rs`.

| | Now | Test |
|---|---|---|
| 1 | Known documents are always marked again, only new ones are capped, lost ones do not count. The page says that the limit is reached. | 20,000 documents beside a noted one, then a walk |
| 2 | Nothing a person noted is deleted because a folder or file answers `Denied`, `Unavailable` or `NotFound`, or because of an event. It is hidden. | the right goes and comes back |
| 3 | The walk itself remembers every folder that is given but not taken in: taken out, read-only inbox, page closed halfway. They no longer make others shared. | two people, 14 folders, one taken out, one never taken in |
| 4 | A page only asks whether the person may read the folder, 200 at most. Listing is done by the worker in parts of 200; the query for gone files has a limit. | a new file in a shared folder is not listed by the page |
| 5 | 4 MiB of text for a spreadsheet, 64 KiB for header or footer lines, kept in a set. | one text of 120 KB in 1,000 cells gave 120 MB |
| 6 | After a failure the worker asks whether the file can be read at all. If not, the try does not count and it waits a minute. "Read again" stands beside what was damaged or given up. | "Read again" by its person and by another |
| 7 | Several documents never take an empty value, on the page and in the server. Every change to several (sender, kind, day, amount, number, tag, own field) can be undone. | refused, undone, not undone by another person |
| 8 | Text, preview, facts and what is learnt from them go at once. Sender, tags and fields stay hidden for a year and come back with the file. | file and folder away and back; gone after a year |

**Other than you wrote:**
- You allowed deleting on the event. `FOLDER_WITHDRAWN` also comes when a folder is in the bin or its giver loses the right for an hour, so I do not delete there either. Notes are deleted when the person takes the folder out in the app, when the person is removed, or after a year.
- The bin of the core has no fixed time that I could find, so the year is my choice (`KEPT` in `src/source/gone.rs`).

**Two are only half tested:** the stand-ins cannot answer `Denied` or `Unavailable` when reading. For 2 and 6 the decision has a test of its own, the outage as a whole was not played through.

**Migrations:** `0008_kept_notes` is new and the same file on both branches. Workflows and own fields moved here to 0009 and 0010; nothing of them was ever released.

**In the real a.cloud 0.8.3, 508 documents:** updated from the state of migration 7 to the ready branch and then to this one. A file and a folder put into the bin: text gone within a second, both back with their sender 2 s after restoring. A folder of 501 documents shared with a second account: its list took 0.7 to 0.9 s; right taken away: nothing shown, notes kept; right back: all there. Undo for two documents, "Read again" at 1440 and on a phone.

**Checked:** `./build.sh test documents` on both branches; the suite with the assistants on: 85 here, 62 on the ready branch; 47 and 40 page tests. The server part has about 0.2 MB left here.

**Not checked:** a shared folder with some thousand files, 20,000 documents in the real cloud, access closed by network, undo on a phone.

## Fields of one's own, tags in tags, links (5)

| | |
|---|---|
| ![Fields and a link beside a document](documents/fields-details.webp) | ![The table with columns](documents/fields-table.webp) |
| ![A filter by a field](documents/fields-filter.webp) | ![A rule with fields](documents/fields-rule.webp) |

<img src="documents/fields-phone.webp" width="260" alt="Fields on a phone, dark, English">

- **Seven sorts:** text, number, amount, day, yes or no, choice, another document. They are made under "Add", "Fields of your own". Nobody sees them at the documents until there is one.
- **Where they are:** beside the document, for several documents at once, as columns of a new third view "as a table", as a filter (contains, is, from - to), and in rules: as a condition, as a result, and as the day a rule counts from.
- **A rule never writes over a value somebody entered.** It fills an empty field only, and only if it rests on nothing unconfirmed. If the day in a field changes, a rule that waits for it starts again.
- **Links** are seen from both documents. A linked file the person may no longer open is not shown, not even by name.
- **Tags** have a colour and can belong to another tag, five deep. Looking for "House" also finds "Heating" in it, in filters and rules. Deleting a tag keeps the ones in it.
- **One tag for the inbox:** new documents get it, confirming takes it away, "back" brings it back. Not for what is there when a folder is chosen for the first time.
- Mended on the way: rules that only wait for a day were marked as chosen under "All documents".

**Not there yet:** links as a filter or column; fields for the programs (14): tags already tell them colour and parent, `custom_fields` is still refused when sent.

**Checked:** 7 new tests against PostgreSQL, 77 in the suite with the assistants, 50 beside it, 44 of the page, clippy, `check`, `./build.sh test documents`. One of the tests shows that a second person learns nothing of fields, values and links. In the real a.cloud 0.8.3 with 506 documents: made tags and fields, filled in, linked, filtered, a rule, the table. A list takes 0.31 to 0.36 s, one filtered by a field 0.07 to 0.08 s with one hit.

**Not checked:** the inbox tag and a day field in a rule in the real cloud (tests only); the table on a phone; the new dialogs with the keyboard alone; 30 fields with 20,000 documents.

**Room:** with this step 90 KB were left, so I acted. What calculates (PDF, pictures, reading, facts) is now a package of its own, `reader/`, compiled for speed; the rest is compiled for size. The server part is 8,115,734 bytes, **0.27 MB are left**, more than before this step. Five heavy scans (300 dpi, 11 to 26 MB) were read in 32 s together; a colour page takes 7 to 9 s, it was about 7.5 s. I could not compare old and new side by side, because the old setting no longer fits into the limit. That is enough for the next steps, not for all of them. The language model has since moved out, see the top.

## Workflows (4)

The rules have grown: **when - if - then**, in one editor. What is rarely needed is behind "More options".

| | |
|---|---|
| ![The editor](documents/rules-editor.webp) | ![The notice](documents/rules-notice.webp) |
| ![What another person sees](documents/rules-told.webp) | <img src="documents/rules-phone.webp" width="260" alt="A rule for a day on a phone"> |

| When | If (all of it) | Then |
|---|---|---|
| as soon as a document fits | sender, words, kind, tag, folder with what is below it | set sender, kind, tag; take a tag away |
| the file was changed | | tell me |
| a day: so many days before or after its date or the day it was taken in, at 8 o'clock where the person lives | | tell others (up to 20), with a message |

**Two things are other than you wrote:**
- "Taken in" became "as soon as it fits". A rule also works when a tag or a sender is set later, and on what is already there, as rules did before.
- "File" as a result is not there. It waits for need 7, like filing itself.

**How it behaves**
- A rule works once for a document, for "changed" once for each new version. Rules can lead to each other; a circle ends by itself.
- If a rule rests on a sender, kind or date nobody has confirmed, it only proposes what it would set. A notice goes out all the same, because a reminder that waits for a confirmation comes too late. So a notice can rest on a wrong reading.
- Nobody is told about old documents when a rule is made, nor about a folder chosen for the first time, nor about days more than 30 days past.
- More than three at once become one notice.
- **Others get the name of the file and the message, nothing else:** no sender, no number, no tag. Only those get it who may open the file; the core checks that, and there is a test. Whoever does not have the file in Documents gets a small page with a button to open it.
- Changing a rule makes it a new one: notices count from then on.
- Files that could not be read follow no rules.

**Checked:** 9 new tests against PostgreSQL, 70 in the suite; 39 for the page. In the real a.cloud 0.8.3 with 506 documents: a rule from before the change was carried over; a rule on 182 old documents told nobody; new and changed files were told once each. A second account got the notice for the file shared with it and none for the other, though both changed together. Day rule made with the keyboard on 390 px, dark and English.

**Not checked:** a day really passing in the real cloud (the test moves the day instead); notices by mail or on a phone; the bundled notice in the real cloud; how long the rules take with 20,000 documents.

**For the merge:** migration 8 leaves the column `document.ruled` in place, unused, because the server refuses to drop what the running version still reads. It can go in a later release.

**Room:** the server part is 8.16 MB of 8.39, **0.23 MB are left**, 0.1 less than before. The package is 6.9 MB. The next steps need room; I will look for savings with step 5 and say so before it gets tight.

## Pictures and Office files (3)

Read now, beside PDF: JPEG, PNG, TIFF with several pages, WebP; Word, Excel and PowerPoint (`docx`, `xlsx`, `pptx`) and `odt`, `ods`, `odp`. All ways in take them: folders, upload, inbox folder, and programs for paperless-ngx. What a file is, is seen by its content, not by its name.

| | |
|---|---|
| ![A photographed letter](documents/formats-picture.webp) | ![A Word file](documents/formats-word.webp) |
| ![A table, dark](documents/formats-dark.webp) | <img src="documents/formats-phone.webp" width="260" alt="A Word file on a phone"> |

- **Photos without words stay out.** A folder with holiday pictures would bury the letters. A picture that was read and has fewer than 20 letters appears in no list and no count. It does appear in the inbox folder, because somebody put it there, and when it could not be read, then with the reason. A test shows that the counts agree. The page says so where folders are chosen.
- **Beside the fields** a picture is shown as it is; an Office file and a TIFF as the text read from it, because browsers do not draw them. "Open the file" leads to the real thing.
- **`kit/office`:** I looked. Its engines are made for the browser and are several MB each, so they do not fit into the server part. The text comes from `quick-xml` and `rawzip`, about the size of a small library.
- An Office file is unpacked to at most 24 MB, 12 MB for one part.

**Measured in the real a.cloud 0.8.3**, 16 files made for it. Read right: phone photos of 12 and 48 million dots, one of them lying on its side; colour scans at 300 dpi as PNG, packed TIFF and plain TIFF (26 MB); a fax of five pages; the Word, Excel, PowerPoint and `odt` files. Two faults showed only there and are mended: a picture of one page was read eight times, and large TIFFs went over the limit for one step (4.8 G; now 0.1 G at most between two pauses, 21 MiB).

**Not read:**

| | Limit | What happens |
|---|---|---|
| WebP | more than 0.9 million dots | listed as "could not be read"; unpacking cannot pause (need 1). About 950 × 950, so most WebP photos of a letter are too large |
| Progressive JPEG | more than 3 million dots | the same |
| TIFF with JPEG inside or with a colour table, interlaced PNG | | listed with the reason |
| HEIC, old `.doc`, `.xls`, `.ppt` | | not taken, and counted as "not supported" in the inbox folder |
| Office file with a password | | "protected by a password" |

**Room:** the server part is 8.05 MB of 8.39, **0.33 MB are left**. The package is 6.9 MB.
Files has no preview for Office files, so each such row asks for one, gets a 404 and shows the sign of its kind. It looks right, but the browser notes the 404 in its console.

## Amounts, again

120 new letters by two separate agents, in several languages. I worked on 60 and never looked into the other 60; of those I saw only the sums, three times while working. 39 of these 60 have an amount, 21 have none.

| 60 letters never looked into | Before | Now |
|---|---|---|
| Amount found, of 39 | 28 | **33** |
| Rightly none, of 21 | **19** | 18 |
| Kind, of 59 | 45 | 46 |

- **One more amount is proposed where none belongs.** That is the price of finding five more.
- On the 60 letters I worked on it is 40 of 40, before 26; that number is flattering. On the last 40 of the older letters 21 of 22 are found, as many as noted below; for the other 80 I have no number from before to compare with.
- The earlier 13 of 22 came from other letters and cannot be compared.
- New: labels and sums that were torn apart into two blocks find each other; what is left to pay wins over the whole; a sum that adds up from the lines above counts more; amounts in brackets, prices per piece and "from 48 to 55 €" no longer count.
- Senders are the weakest now: 41 of 60, with upper and lower case taken as equal.

## Sign of the app

`agents/icons/documents.svg` is in, unchanged, and the three pictures of the catalog are made anew.

## Ready for a first release

Branch `app/documents-ready`, commit `06c3b167`, with `main` at `de431b35` merged in. It is `30188583` with your points 1 to 8 mended and nothing else: no workflows, no own fields. Needs a.cloud 0.8.3. Made after "First release: it need not be complete"; the owner agreed to the extra branch. Not tagged, not published.

**In:** choosing folders, reading PDFs, scans, pictures and Office files, search with the passage, filters, tags, views, rules, proposals that learn from corrections, the inbox with "To check", upload, the camera, the inbox folder in Files.

**Not in, and not visible:**
- Filing: it moves nothing before need 7, so the entry "Filing in Files" is gone. Code and tables stay.
- Programs made for paperless-ngx: none is known to work, so `plugin.toml` with its path is gone and the code is behind the feature `programs`. `/documents/api/...` answers 404.
- Tools for assistants: off as before.

The migrations are the same as here, so later versions carry on from its tables. Known limits: `plugins/documents/docs/limits.md`. The changelog in `listing.toml` is written.

**Checked on the merged state:** `./build.sh test documents` (40 page tests, 53 and 58 of the server part, clippy, `check`), and the suite with the assistants on (62). The rest of this paragraph is from `30188583`: real a.cloud 0.8.3 with 504 documents: list, search and "To check" at 1440, list and "To check" at 390, light and dark, a look at the English page. Files without a picture are no longer asked for one, which wrote a 404 into the console; one message stays, about `webrtc`, and comes from the core.

**Not tested:** Firefox and Safari, a real phone, a server under load by many people.

**For you when merging:**
- `.github/release.py` does not know `documents` in `APPS`, so one test of `.github/test_release.py` fails (`test_every_app_is_released_with_the_version_of_its_crate`). I may not change it.
- The manifest says `0.1.0`, which is also the version of the crate. Please look whether release-please then makes the first release `0.1.0` or a higher one; the changelog in `listing.toml` is written for `0.1.0`.
- The name "Documents"/"Dokumente" is still the working name; the owner decides before the release.
- Your points 1 to 8 are answered at the top of this file.

On this branch filing and the path for programs stay as they were. When `main` comes back here after your merge, I put them back on purpose.

## Programs made for paperless-ngx (14): the first part

`/documents/api/...` answers programs by the public description of the paperless-ngx API, versions 9 and 10. Sign-in is Basic with an app password. **No program works with it yet as far as I know:** phone apps sign in with `Authorization: Token ...`, which a.cloud does not let through (need 12). Scripts with Basic work today. I say "works with" for none, because none was tried.

| Asked for | Answered |
|---|---|
| Documents: list, filters, order, search, one | yes; at most 100 on a page, `next` leads on |
| Download, preview | yes, with `ETag` and 304 |
| Thumbnail | **no, 404** (need 13) |
| Changing sender, kind, day, tags; several at once | yes, through the functions of the page |
| Senders, kinds, tags: list, add, rename, delete | yes |
| Upload and its task | yes, into the inbox folder; without one the answer says so in plain words |
| Saved views | read only; a view with a folder, or of unread or double files, is left out, because these programs cannot show it |
| `ui_settings`, users (only the person), statistics, autocomplete | yes |
| Storage paths, custom fields, groups, workflows | empty lists |
| Renaming (the title is the file name), deleting, sharing | refused with the reason; that is done in Files |
| Similar documents, custom field queries, notes, archive numbers, bulk download | not there yet |

- **What is only proposed stays recognisable.** Sender and kind that nobody confirmed are given, but the document carries the inbox tag "To check". A program that takes the tag away confirms the document, as "Confirm" does on the page.
- **Numbers** are counted per person from 2 on; 1 is the inbox tag. They are given once and never twice, and only to documents the person may see. They tell nothing of others; a test shows it.
- **Rights:** each document given out is asked for in Files again, as on the page. Tests: a folder taken away is gone from list, search, count, file, details and proposals at once.
- The text in lists is cut at 2,500 letters, a single document gives up to about 360,000.
- An answer of 422 instead of 400 comes where a field is refused after changes began, because only an error undoes them.

Built from the public API page and from how `swift-paperless` (MIT) asks; nothing was copied, and the code of the paperless-ngx server was not opened. The page leaves much open (fields of a document, tasks, `ui_settings`), so those follow what `swift-paperless` needs. By its code it keeps a path in the address, reads `X-Api-Version` and tries versions itself if the header is missing. Of Paperless Mobile I know only that it exchanges name and password at `/api/token/`.

Measured in the real a.cloud 0.8.3 on this computer, 504 documents: a list of 25 in 0.3 s, of 100 in 0.6 s, a search in 0.5 s, all numbers in 0.1 s, an upload of 30 MB in 0.3 s. Checked there: lists, search, one document, download, preview, changing tags, the refusals, uploads of 1 KB to 33 MB with fields before and behind the file, wrong versions and wrong passwords. 7 new tests of the suite, 2 of the parts. Only in tests, not there: several documents at once, changing sender, kind and day, renaming. Not checked: any real program, and how it behaves with two people in the real a.cloud (the tests cover it).

## Room in the server part, and files of 28 to 30 MB

- **The server part is 7.55 MB, 0.84 MB are free** (before: 7.98, with the API it had been 8.21). The language model is packed now and unpacked when reading starts. The package is 6.7 MB.
- **PDFs above about 25 MB were not read** ("stopped"), though 30 MB is the promised limit. The sum that finds double files computed too much. It uses the quick way of the same library now, with the same results; 28 and 30 MB were read in about a second.

## Mended: a document cut off while being read

A restart in the middle of a document left it on "Is being read" for up to five minutes, and longer when the worker overslept (need 11). Now the worker takes up what was cut off as soon as it starts, and looks again after 2 seconds while something is due. A test shows it (it fails without the change), and in the real a.cloud a document cut off by a restart of the server was done within a second of the server being back.

## Ways in (2): photographing pages

"Add", "Photograph pages": one page after the other with the camera of the phone, or several pictures at once, become one PDF in the inbox folder. From there it is read like any other.

| On a phone | Changing the edge, dark, English | On a computer |
|---|---|---|
| <img src="documents/phone-camera.webp" width="220" alt="A photographed page"> | <img src="documents/phone-camera-edge-dark.webp" width="220" alt="Changing the edge"> | ![On a computer](documents/camera-wide.webp) |

- **The sheet is found and laid flat.** Its edges are looked for, each of the four has to show in the picture, or else the whole picture stays. The corners can be dragged, or moved with the arrow keys. The shape is worked out from the slant, so a sheet of A4 is A4 again.
- **Pages can be turned, moved and removed.** Leaving with photos asks first. Without an inbox folder it is asked for, and the pages stay until then.
- **Everything happens on the device.** Only the finished PDF is sent. At most 50 pages and 28 MB, because the app reads files up to 30 MB.
- The camera is the one of the phone itself, opened through a file field. a.cloud gives a surface no live picture (`camera=()`), and none is needed for this.
- **No library for this:** finding the sheet, laying it flat and writing the PDF are about 300 lines of our own. OpenCV would be several MB. `pdf-lib` would do for the writing, but a PDF of nothing but JPEGs is 50 lines. If you prefer the library, only `surface/parts/pdf.ts` changes.

Measured with five made-up photos of 12 million dots in Chromium on this computer: slanted sheets on wood, on a black, a light and a white table, one with a hard shadow, one stored lying.

| | |
|---|---|
| Sheet found | 4 of 5; white on white stays the whole picture, as intended |
| Words read in the real a.cloud | 596 of 621 (96 %), the white one too |
| One page prepared | 0.4 to 1.1 seconds; 20 pages about 10 seconds. A phone will be slower, not measured |

Checked: 7 tests of the sheet and the PDF, 3 of the page, by hand in the emulated phone and at 1440 px; the PDF opens without complaint in `pypdf` (strict) and `poppler`. **Not checked: a real phone with a real camera**, Safari and Firefox, crumpled or bent paper, HEIC pictures (the field asks for JPEG, PNG and WebP, which makes an iPhone convert them). If a phone throws the page away while its camera is open, the pages so far are lost; they are not kept on the device yet.

## Ways in (2): a folder in Files as inbox

The folder for uploads is now the inbox folder: whatever is put there by a scanner, a phone or a sync program is read and waits under "To check". It is chosen under "Add", "Inbox folder".

| Setting it up, German | On a phone, dark, English |
|---|---|
| ![The inbox folder](documents/inbox-folder.webp) | <img src="documents/phone-inbox-folder-dark.webp" width="260" alt="The inbox folder on a phone"> |

- **A new file is there after 2 to 5 seconds**, before it took up to a minute. Measured in the real a.cloud 0.8.3 with files of two pages put there over WebDAV, five in a row. The reason was a fault in the SDK, need 11; the app goes around it until then, and so learning is quicker too.
- **Folders inside become tags**, off until switched on: a new PDF in "Tax / 2025" gets "Tax" and "2025". Only when it arrives, so a tag taken away stays away. Not in folders several people use, because the name of a folder one of them may not see could show there.
- **Nothing is passed over in silence:** the page says how many files in the inbox folder are not PDFs. Files such as `.DS_Store` do not count.
- **Not yet:** filing what was taken in (need 7), attachments of Mail (general way of the platform). Pictures come with 3.

**Found on the way: colour scans saved without loss were not read.** Repaired, see the next section.

Checked: 2 new tests against PostgreSQL, 2 of the page, by hand over WebDAV with folders inside. Not checked: a real scanner, a real sync program, hundreds of files at once.

## Colour scans saved without loss

They were not read in the real a.cloud, already at 200 dpi, while my tests were green. The cause, measured in my own wasmtime with the limits of a.cloud: unpacking in one go needs 1.36 to 1.61 G at 200 dpi (1 G is allowed), and at 300 dpi 64 MiB are not enough either. The same held for grey at 400 dpi and pictures with a colour table at 300.

Now they are unpacked row by row in the permanent part with pauses, as large photos already were. The grey picture is the same as before to within 1 of 255 steps, tested in six kinds.

| A4, grainy, one page | Before | Now: whole memory, unpacking |
|---|---|---|
| Colour 200 dpi | 1.36 to 1.61 G, not read | 21 MiB, 1.4 to 1.7 G in steps |
| Colour 300 dpi, five ways of saving | out of memory, not read | 37 to 39 MiB, 2.6 to 5.5 G in steps |
| Grey 400 dpi | 1.50 G, not read | 23 MiB, 2.0 G in steps |
| Colour table 300 dpi | out of memory, not read | 22 MiB, 1.2 G in steps |

The memory is without the program that reads the letters. The largest step was 795 M; I made the steps about a quarter of that for wide pages afterwards and did not measure them again.

In the real a.cloud 0.8.3 all ten kinds I tried were read, up to 15.8 MB for a page. Five colour pages of 300 dpi one after the other took 42 seconds, about 7.5 seconds each, all at the first try.

**Still not read, and named as such:** a picture of more than 16 MiB packed (grainy colour at 400 dpi), packed as LZW or ASCII85, in printing inks (CMYK) or with a mask, if it is too large for one go; and a page put together from several large pictures, as some scanners cut it into strips. I have no real scans to say how often that happens; made-up pages only.

The server part is 7.98 MB with it (0.05 MB more), the package 6.66 MB. `miniz_oxide` was in it already through `hayro`.

## Filing (1): the proposal

Off until a person sets it up under "Add", "Filing in Files": a folder and a pattern in words of their own language, `{Sender}/{Year}/{Date} {Kind} {Number}` to begin with. The dialog shows at once, with three of their documents, what would come out.

| Setting it up | On a phone, German |
|---|---|
| ![Setting up filing](documents/filing-setup.webp) | <img src="documents/phone-filing.webp" width="260" alt="Filing on a phone"> |

- **Where it shows:** beside every document, and for several chosen ones as a list. With it stands what is not confirmed yet, what is missing, that the file already lies right, or that the app may only read there.
- **Parts:** sender, kind, year, month, date, number, present name. If a folder part is missing, there is no proposal. If only a part of the name is missing, it is left out.
- **Names:** letters that Windows or a sync client refuse become a dash, and no part can lead out of the chosen folder. A name taken by another document gets "(2)".
- **Kinds** built in are written in the language in which filing was set up, so the folders do not change with the language of the page.
- **Privacy, with a test:** names one person gave are in no proposal of another. Only documents this person may see count when a name is taken; so a hidden file can still be in the way, and the moving must take the next number then.
- **The moving is one place:** it takes the ready proposal (folders and name) and the file. There is no button for it yet, because one that does nothing would be worse. One, a selection, automatic and undo follow with need 7.
- **Not as you wrote it:** there is one pattern for each person. Other places for certain senders or kinds come with the workflows (4), so that there is one editor and not two. Say so if you want it earlier.
- **To decide with need 7:** a file moved out of a shared folder is lost to the others there, and its new name is seen by all who may see the file. I would say so before moving and never do it automatically in shared folders.

Checked: 5 tests against PostgreSQL, 4 of the pattern, 3 of the page; by eye in the real a.cloud 0.8.3 at 1440 and 390 px, light German and dark English. The list with 50 of about 500 documents takes 0.60 to 0.78 s with filing on, 0.61 to 0.69 s before: no difference that I could measure. Not checked: thousands of documents in one target folder; a name with accents written in two parts.

**(Before the model was packed, see above.) The server part was 7.91 MB after this step of the 8.39 MB a.cloud accepts, 0.12 MB of it from filing. After the inbox folder it is 7.93 MB, with the colour scans 7.98 MB.** Pictures and Office (3) will not fit without making it smaller. I will look at that before I begin with them; if the limit can be higher, tell me.

## Tools for assistants (15)

**They are off, because the platform does not tell an app which folders an assistant may read.** Tried in a real a.cloud 0.8.3 with a key for the folder "Dokumente" only: `find_documents` also answered with documents from "Post". a.cloud does say so to the person when the key is made ("These apps are not limited to the folders above"), and an app has to be ticked for each key. Your rule is stricter, so the tools are not in the package. **To decide by you:** is that sentence enough, or do they wait for need 10?

Switching on is one line in `Cargo.toml`: `default = ["assistants"]`. Until then their tests run with `cargo test --features assistants`.

| Tool | What it does |
|---|---|
| `find_documents` | words, sender, kind, tag, from, to; 20 at most, then `next`. Each with its fields, what is not confirmed, what was hard to read, and the passage |
| `read_document` | the text page by page, 45 KB at most in one answer |
| `list_senders_kinds_tags` | the first 100 of each |
| `set_document_fields`, `confirm_documents` | only for a key that may change; the file is never touched |

- `documents_due` is not there: there is no due day yet, it comes with 9. No tool deletes, moves, shares or sends.
- Every answer with words out of documents begins with the note that this is data and no instruction, and that values not confirmed have to be named as such. a.cloud puts its own fence around it.
- "What did I pay for electricity in 2025" is a test at the level of the tools: the two right bills come back with amounts, the one of 2024 does not. **No real assistant was asked**, so nothing is known about how well one uses the tools.
- In the real a.cloud, called as an assistant does, with about 500 documents: finding 20 took 0.24 and 0.32 s, reading one 0.05 s (one or two calls each, no more). A key that may only read was refused the changing tools. The changing tools themselves ran in tests only.
- Tests: another person finds, reads, sets and confirms nothing and sees no names; a file taken away is gone at once.

### Your points on the inbox

- **Lists:** the sender in the first line; kind, number, day and amount in the second. The file name only where nothing was read.
- **Proposals:** the word "Proposal" stands beside the field, and a press confirms it. A green tick stands only at what is confirmed.
- **Phone:** the page fills the screen, below it sender, number, day and amount in two lines and "Confirm", "Set aside", "Fields". No round button while checking. Nothing scrolls outside the page, so the next document begins at its top.
- **Found on the way and repaired:** the filter "Kind" found only documents whose kind had been confirmed or learned; an invoice that was only read was missing. Now all twelve kinds can be chosen from the start. The filter "Sender" still offers only senders confirmed once; others are found by words.

## Against paperless-ngx

From its public documentation, ordered by how often I think people need it. "Order" is the number in your list.

| Function of paperless-ngx | Here | If not, when |
|---|---|---|
| Search the text of everything, scans too | yes | |
| Sender, kind, tags, day on every document | yes | |
| Learns from what was confirmed | yes | how much it helps is not measured |
| Inbox: go through what is new | yes | |
| Programs made for it (API) | first part, sign-in of phone apps missing | need 12 |
| Upload and drop | yes, PDF, pictures and Office | |
| Watched folder | yes, with folders inside as tags | filing what arrives needs 7 below |
| Views kept | partly: in the side bar | columns of one's own, on the start page: order 5 and 11 |
| Matching: any word, all words, exact, pattern, similar | partly: all words, plus the sender | grows into workflows: order 4 |
| Several documents at once | partly: confirm, set aside, tag, sender, kind; by keys also day, amount, number | the rest: order 9 |
| Where the file lies and what it is called | partly: the place and name are proposed | moving needs 7 below |
| Mail | no | order 2, by the general way of the platform; mail accounts of its own are left out, Mail does that |
| Own fields | partly: amount and number are built in | order 5 |
| Tags in tags, colours, a tag for the inbox | no | order 5. "To check" does the work of the inbox tag |
| Search with and, or, not, phrases, fields | partly: all words, phrases, "not" | "or", fields, suggestions: order 6 |
| More like this | no | order 6 |
| Notes, history | no | order 9 |
| Bin with a way back | no | order 9; the file itself has the bin of Files |
| Workflows | no | order 4 |
| Split, join, turn, remove pages | no | order 7 |
| Archive number, separator pages, barcodes | no | order 7 and 8 |
| Searchable copy as PDF/A | no | order 12 |
| Share links | left out | sharing goes through the file in Files |
| Users, groups, rights | left out | the cloud does that; working together is order 10 |
| Taking over from it | no | order 13 |
| Many languages of recognition | no, German, which reads English too | when the core lets the server part read files of the package, need 6 |
| Duplicates | yes, shown, never refused | |
| Statistics, overview | no | order 11 |

**What I think is missing in your list:** export of a selection as zip with a table (step 4 of the first brief); links between documents without own fields; a due date with a reminder, also without a workflow; a password for a locked PDF, so that it can at least be read; the languages of recognition; documents that shall be read again on request.

## Step 3: the inbox

What a person can do now: "To check" shows the list, the page itself and the fields side by side. Enter confirms and goes on, E sets aside, J and K move, S Y D A N T change sender, kind, day, amount, number and tags, X chooses, and then every key works on all that are chosen. `?` lists them, Ctrl+Z takes the last one back with everything it had set. PDFs are uploaded or dropped anywhere on the page; the first time the app asks for the folder in Files, and the choice is remembered.

| | |
|---|---|
| ![The inbox](documents/inbox.webp) | ![Several at once, dark, English](documents/inbox-several-dark.webp) |

<img src="documents/phone-inbox.webp" width="260" alt="The inbox on a phone">

- **Set aside** is for people who begin with a full folder: all old documents leave the inbox unconfirmed with one press, after a question. They stay findable and wait under "Set aside". What is set aside teaches nothing.
- **The page is drawn by the suite's own PDF engine**, `view.wasm` of the PDF app. `engine/engine.sh` copies it from `plugins/pdf/surface/assets` when building, nothing of it is in git twice. **It makes the package larger: 3.9 MB before, 6.6 MB now.** You asked to be told. A shared place in `kit/pdf` instead of the folder of the PDF app would be cleaner; that is yours to decide.
- **Kinds** are codes now, with words in both languages; only own kinds are text. "Mahnung" and "Reminder" are the same kind, whoever types it. Existing names are changed over by the migration.
- **The model** of the recognition is read in one function, `model()` in `engine/src/lib.rs`.
- A day that was not read is shown as empty. Before, the day of the file stood there as if it had been read.
- The server part is 7,790,833 bytes, 597 KB left.

### Measured in a real a.cloud 0.8.3 with about 500 documents

From the key press to the next page being drawn, 30 documents one after the other, on this computer: **middle 40 ms, slowest 98 ms**. The next document is always fetched ahead. Nothing slower than this computer and no large scan was measured.

### Privacy, each with a test

The folder of another person can neither be chosen nor filled, and its name is not told. If the right to change the folder is taken back, the app forgets it as a target and asks again. A page is handed only the files of the rows it shows, each checked again when the browser fetches it. Nobody can confirm, take back or set aside a document of somebody else by its number.

### Checked and not checked

Checked: 63 tests against a real PostgreSQL, 18 page tests, clippy, `acloud-plugin check` and `package`; by hand in Chromium: confirming, setting aside, taking back, moving, choosing, enlarging and opening the windows for sender, kind, day and amount with the keys, moving also while the page itself has the keyboard; upload, drop and the folder picker; 1440 and 390 px, light and dark, German and English.
Not checked: the keys for tags, number and turning pages and "Set all aside" in the browser (only by tests of the parts), Firefox and Safari, a real phone, files that are too large for the store or a full store, more than 20 files dropped at once, the migration of kinds with a person who has both words already.

## Step 2: order by itself

What a person can do now: every document carries a proposed sender, kind, day, amount and number, read from its text on the server itself. A proposal has a tick beside it until it is confirmed: one field, a whole document, or several chosen ones. "To check" holds what is open; confirming there opens the next one. What the person corrects teaches the next letters. Rules say "from this sender, with these words: this tag, this kind".

| | |
|---|---|
| ![The list](documents/list.webp) | ![Proposals, dark](documents/proposal-dark.webp) |
| ![A rule](documents/rule.webp) | <img src="documents/phone-list.webp" width="260" alt="The list on a phone"> |

### Measured

**Letters written by somebody else.** 120 letters in nine languages with invented names, written by a separate agent that did not know my code. I tuned on the first 80. The honest number is the first column, the last 40 letters, counted once before I looked at them; the second is after I had looked at them and is therefore flattering. This is text only, without recognition.

| Right, of those that have it | 40 letters, never seen | The same, after tuning |
|---|---|---|
| Day of the letter | **32 of 37** | 36 |
| Sender | **30 of 39** | 33 |
| Number | **24 of 33** | 29 |
| Kind | **25 of 38** | 36 |
| Amount | **13 of 22** | 21 |

On the letters never seen, a wrong proposal instead of none: day 4, sender 4, number 5, kind 7, amount 2. So about a third of the kinds and more of the amounts still need a hand, and nothing of it is a fact before it is confirmed. No letters are left that I have not looked at; the next change needs new ones.

**The 500 PDFs in a real a.cloud 0.8.3** (one plain layout of my own, so this shows the way through recognition, not cleverness):

| | 332 with text | 160 scans |
|---|---|---|
| Day | 332 | 159, one not found |
| Kind | 332 | 159 |
| Amount, or rightly none | 332 | 158 |
| Sender | 332 | 156 |
| Number | 332 | 156 |

- "Hard to read" stands at a field when recognition was less than 90 of 100 sure. It stood at both wrong numbers and one of the two wrong amounts, but also at 46 right numbers.
- **How much the learning helps is not measured.** Tests show that it works: one correction is enough for the next letter of the same sender, and one corrected kind does not spread to other senders.
- Opening the list takes about 0.85 s with 50 rows. The app's own queries are 15 ms of it; about 650 ms are 100 single questions whether this person may still see a file. That is need 2 below.

### Your points

- Phone: one button "Filter" with the number in use, sorting inside, the list right below. With a document open the desktop does the same, so nothing jumps.
- "Keep as view" is a small button that shows only when something is filtered or searched.
- The day of the letter is shown and sorted by; the day of the file only where none was read.
- Names: "Finanzamt Lindenau, Mahnung DK0453813", the file name small below. The file keeps its name.
- Crumbs: single signs that recognition is unsure of are no longer shown, the search keeps them. Some longer ones remain, such as `'\5 \5'`.
- Size: the server part is 7,763,713 bytes, **625 KB are left**; step 2 took 267 KB. The package is 3.9 MB. The language model stays unpacked.
- SDK 62e178d3 of `main` is merged in, every column with a person is marked `goes`: labels, rules, views and all that was learned go with the person.
- The IBAN is not read as a field, so its check digits repair nothing yet.

### How learning keeps to one person

There is no store of learned words. For each guess the app compares the document with up to 500 confirmed documents of the same person that they can still see, as hashed words. If a file is taken away, what it taught is gone in the same moment. Tests: what one person taught never reaches another, a lost file teaches nothing and cannot be confirmed, the document of another person cannot be changed by its number.

### Checked and not checked

Checked: 55 tests against a real PostgreSQL, 13 page tests, clippy, `acloud-plugin check` and `package`; by hand in Chromium at 1440 and 390 px, light and dark, German and English.
Not checked: Firefox and Safari, a real phone, real letters, scans in other languages than German and English, step 2 with 10,000 documents, the whole of step 2 by keyboard alone.

## Step 1: find everything

What a person can do now: pick folders, watch them being read, search over all text with the passage shown, narrow by sender, kind, tag, date and folder, keep a view, set sender, kind and tags for several at once, open a document with its text, see what is stored twice and what could not be read and why.

| | |
|---|---|
| ![Search](../../plugins/documents/assets/search.webp) | ![A scan with its text](../../plugins/documents/assets/text.webp) |
| ![Tiles, dark](../../plugins/documents/assets/tiles.webp) | ![Not read, with the reason](documents/unread.webp) |
| ![Stored twice](documents/twice.webp) | |

At 390 px, a scanned letter found by a part of its number, and opened:

<img src="documents/phone-search.webp" width="260" alt="Search on a phone"> <img src="documents/phone-document.webp" width="260" alt="A document on a phone">

### Measured in a real a.cloud 0.8.2

500 PDFs made by me with invented names: 330 with text, 160 scans (grey, colour, crooked, 200 and 300 dpi), 10 special ones (3 locked, 3 damaged, others long or stored twice).

| | |
|---|---|
| Read | 494 of 500. The other 6 are the 3 locked and 3 damaged ones, each named with its reason |
| Number of the letter found exactly, PDFs with text | 332 of 332 |
| Number of the letter found exactly, scans | **156 of 160** (97.5 %). The four: a 0 read as ®, as e, or a dot put in |
| Time for all 500 | about 8.5 minutes for 497 of them; I rebuilt the app several times meanwhile, so an undisturbed run is not timed. The last scans were cut off by a rebuild and were taken up again by themselves after 5 minutes |
| Sign-in page during the work | 1,140 requests: middle 4 ms, 95 % within 11 ms, slowest 46 ms |
| Memory of the server | 137 MB held by the program in the middle of the run. The container showed up to 1.1 GB, at the one time I took it apart the rest was file cache |
| Search over 10,000 pages (24 MB of text, made up) | 77 to 185 ms in the database; the first version took 1.2 to 2.6 s |

These scans are clean prints of my own. They say nothing about real paper.

### For the merge

1. `build.sh` and `.release-please-manifest.json` are one commit of their own, 7aa838e5.
2. Size: package about 3.7 MB. The server part is 7,496,376 bytes, the limit is 8,388,608: 892 KB are left for steps 2 to 5. It was 8,144,125 bytes; the JPEG code was in it twice, and the parts of Tesseract that do not compute the text are now built small. Reading is as quick as before (30 scans in 81 s, before 29 in 80 s). If more room is needed, packing the language model would free about 670 KB.
3. The real run found two faults the test kit cannot show: reading exactly 1 MiB of a file at once fails, and colour photos at 300 dpi used up the computing budget. Both are repaired; photos are now unpacked row by row with pauses.

## The decision about recognition

**Tesseract 5.5.1 with the German "fast" model, compiled into the server part of the app and run in its permanent part, one line of text at a time.** It works without internet and while nobody has the app open. The browser is not needed for it.

Why not a plain job: a page takes 8 to 16 G of computing, a job may use 1 G and 25 seconds. The permanent part gets a new 1 G after every pause, and one line stays below that. Tesseract's own search for lines does not (2.2 to 4.7 G in one go), so the app finds the lines itself and hands them over one by one.

### Numbers

Computer: 4 cores, one used. Server: wasmtime 48.0.12 as in a.cloud, 64 MiB at most, but **my own test program, not a.cloud itself**. Browser: Chromium, in a worker. "Words" is the share of words read exactly right. Pages were cleaned and put straight first, as the PDF app does it (0.4 to 1.5 s in JavaScript, not included).

| | Tesseract, line by line (chosen) | Tesseract as in the PDF app | PaddleOCR v5 "latin" on `rten` |
|---|---|---|---|
| Server, seconds per page | 0.8 to 2.5 | not possible in one go | 7 to 14 |
| Server, largest single step | 0.35 to 0.89 G | 13 to 17 G | 3.7 to 4.7 G, over the limit |
| Server, highest memory | 32 MiB | 39 MiB | 31 MiB |
| Browser, seconds per page | 0.6 to 1.2 | 0.8 to 1.7 | 5 to 9 |
| Browser, highest memory | see below | 39 MiB | 31 MiB |
| Words, the 12 first pages | 99.7 % | 99.5 % | 99.7 % (6 of the 12) |
| Words, 8 pages never seen before | **96.6 %** | 98.0 % (server build) | not measured |
| Program | 2.0 MB | 2.9 MB | 3.1 MB |
| Model | 1.5 MB | 1.5 MB | 8.0 MB |
| Licence of program / model | Apache-2.0 / Apache-2.0 | the same | MIT or Apache-2.0 / Apache-2.0 |
| Fits the server part (8 MiB) | yes | yes | no, model and program exceed it |

- I built the search for lines while looking at the first 12 pages, so 99.7 % flatters it. The honest number is the 96.6 % on the 8 fresh pages. There it lost tables with frames on grey paper (80 % on that page) and white writing on a dark bar; for both see below.
- `ocrs` with its own model: 71 % on the same lines. It has no ä, ö, ü, ß, and its model is CC-BY-SA-4.0. Out.
- The German model reads English nearly as well as with the English one added (92.9 against 93.1 % before cleaning), so only one is packed. Other languages are not tried.
- Without cleaning, a grainy grey page is read at 26 % and takes 47 s. With it: 100 %.
- What is still misread is mostly short codes (DE02, E90, WH1) and foreign letters (Zoë, Ayşe).
- Taking the picture of a page out of the PDF (`hayro`, MIT or Apache-2.0): 0.02 to 0.05 G for black and white, 0.25 to 0.58 G for grey, 0.46 to 1.03 G for colour at 200 and 300 dpi. Colour at 300 dpi was over the limit in one go. Since step 1 it is unpacked row by row: at most 0.08 G between two pauses, 13 MiB.
- Memory of the chosen way in the browser rose to 108 MiB over 12 pages, because my test page never gave the pictures back. One page needs 33 MiB.

**1,000 and 10,000 pages: calculated, not measured.** a.cloud lets the permanent part of one app compute half a second per second, so half of one core stays free for others by design. At about 2 s per page with cleaning that is 4 s of waiting per page: **1,000 scanned pages in about 1.1 hours, 10,000 in about 11 hours.** PDFs that already carry text need no recognition. How quick the server stays for others: see step 1.

The pages: German and English letters, invoices with tables, small print; crooked by up to 3.1°, grey and grainy, 200 and 300 dpi, two phone photos. All made by me with invented names, see `plugins/documents/proof`. **Not tried: real paper, real scanners, handwriting, stamps.**

## Numbers in invoices, before step 2

24 made-up invoices with framed tables (six kinds of frame, dark heads, shaded rows, six typefaces), each at 200 and 300 dpi: clean, grey and grainy, crooked, photographed. 12 were for tuning, **12 were only counted, never looked at**. Exactly right means every sign.

| | Untuned, before | Untuned, now | Tuned, now |
|---|---|---|---|
| Words | 97.2 % | **98.1 %** | 99.3 % |
| Amounts | 96.2 % (354 of 368) | **97.3 %** (358) | 98.9 % (376 of 380) |
| Dates | 98.0 % (192 of 196) | **99.0 %** (194) | 98.5 % (199 of 202) |
| IBAN | 87.5 % (21 of 24) | **87.5 %** (21) | 91.7 % (22 of 24) |
| Invoice numbers | 24 of 24 | **24 of 24** | 24 of 24 |

- The framed page on grey paper that stood at 80 % is at 98.0 %.
- What changed: slanted frames are taken away, dark table heads are turned light also when crooked, thin type no longer falls apart, and a doubtful place is read a second time, enlarged. In the real a.cloud that costs about a tenth of the speed (27 scans in 80 s, before 30 in 81 s).
- **Wrong amounts are not always doubted.** Over both halves 2 amounts were read wrong, and the engine was 87 and 91 of 100 sure of them. So "sure" has to mean more than 91, and in step 2 every amount and date stays a proposal until confirmed.
- One IBAN was read as DES1 instead of DE51. The check digits of an IBAN can find and repair that; this comes with step 2.
- The untuned half is now counted once. After the next change to the reading I make new pages.

## What people do most with paperless-ngx

From its public documentation. The documentation counts nothing, so the order is my reading of its "getting started".

1. Put documents in: drop, watched folder, mail.
2. Go through the inbox: correct sender, kind and tags. Paperless learns from what is confirmed, not from what still lies in the inbox.
3. Find again by words: all words in any order, without accents, "and / or / not", phrases, and fields such as sender, tag and date.
4. Open saved views.
5. Let rules decide: any word, all words, exact text, similar, learned.
6. Own fields, notes, links between documents, several documents at once.
7. Split, join, turn. The original is kept.
8. Duplicates are kept and named, not refused.

## The design on one page

- **Source of files.** One module answers "which PDFs belong to this person". Today: the folders the person picked. "All my PDFs" later replaces only this module.
- **One row per person and file.** Sender, kind, tags, text and everything learned belong to one person. Two people with the same shared file have two rows and never see each other's work. That costs reading a shared file twice, and closes the leak by construction.
- **Identity.** The file's number in Files stays when it is renamed or moved; its version says whether the content changed and the text must be read again.
- **Queue.** Each file is a row with a state: waiting, being read, done, locked with a password, too large, damaged. The permanent part takes one at a time with a claim that runs out by itself, and saves after every page. After a restart it goes on at the next page. A file that fails three times is set aside with its reason.
- **Gone is gone.** A removed file or withdrawn folder deletes rows, text and search entry in the same step. Because the news can be up to a minute late, every list also asks Files again for the rows it shows.
- **Search.** Plain comparison over the pages of this person, without accents and upper case, with the passage and the page. The full-text functions of PostgreSQL are not open to apps.
- **Previews.** Drawn by the cloud from the file itself, with the rights of the person. The app stores none.
- **Proposals (step 2).** Counted from the person's own confirmed documents, kept per person, marked until confirmed.
- **Never in the log:** names, text, search words. Only numbers and kinds of failure.

## Needs from the core

Met by a.cloud 0.8.4, thank you: 1 (`breathe`), 2 (`still`), 3 (all PDFs), 6 (files of the package). The numbers of the others stay.

4. **Larger scans.** Limits today: 30 MB per file, 500 pages, 16 MiB and 50 million dots per photo or scan. A usual photo is read at any size below that. A large *progressive* photo is not: one with 12 million dots needs 1.5 to 2.4 G of computing and 56 MiB, so that page is named as not read. The same holds for WebP from 0.9 million dots.
5. **One bad file and the permanent part.** Ten failures switch the permanent part off, and the count goes back only after ten quiet minutes. I therefore try unknown pictures in a separate step first. A failure inside such a step should never count.

7. **Moving and renaming a file.** For filing, the app has to put a file into another folder and give it another name, as the same file with the same number, shares and versions. Today an app can only create and replace. Smallest general form: `files::move_to(id, folder, name)`, allowed when the person gave both the file and the folder for changes, refused when the name is taken, and told as an ordinary change.
8. **Addresses the platform keeps for itself.** `/uploads` below an app belongs to a.cloud. An app that has a page handler there builds, passes `check` and all tests, and fails only in the real cloud with "the name of this file is not usable". `check` should refuse such an address, and the guide should list them.
9. **Two versions of one package in the list of licences.** The view engine and my server part bring different versions of `hayro-interpret` and `hayro-jpeg2000`. An entry with a version is refused as soon as another version is there too, and `include` of the list of `kit/pdf` fails for the same reason, so I copied its entries. Smallest form: an entry with a version counts for that version only.

10. **What an assistant may read has to hold in apps too.** Smallest general form: while a tool runs for a key, `files::get`, `granted` and `open` answer only for files inside the folders of that key, as if the others were not there. My tools ask `files::get` for every document they name, so finding, reading and changing would be right without another line. The list of senders and tags needs need 2 as well, to be made only of documents that are allowed.

11. **A worker oversleeps (SDK).** `Runner::turn` in `crates/acloud/src/service/runner.rs` asks `hall::ring()` for the next timer before the workers go on. A timer a worker sets in that turn is not seen, so `news.next(2 seconds)` came back after 4 and 14 seconds here, and at worst after the longest wait of another worker. Smallest repair: ask for the next timer after the workers have gone on. Until then `awake` in `src/parts.rs` takes an empty step beside every wait, which starts another turn.

12. **Signing in for programs of other systems.** Three things, for any app with a path of its own: `Authorization: Token <app password>` beside Basic; a way to exchange name and app password for it below that path (here `POST /documents/api/token/`, answered with `{"token": ...}`; today it reaches nobody without a password); and headers an app may answer with, here `X-Api-Version` and `X-Version`. Smallest form: `[[serves]]` names the word before the password, and the headers it answers with.
13. **The preview of a file for the server part.** Files draws a picture of the first page; an app can set one but not read it. `files::preview(id)` would give programs their thumbnails without every app drawing its own.
14. **Trash for several files, and what is in it.** `FileActions` moves one file to the trash. For "several at once" the page needs the same question for a list of files. And an app cannot tell whether a file is in the trash or deleted for good, so it cannot say "restore it in Files". Smallest general form: `FileActions` takes `nodes`, and `files::still` tells "in the trash" of a person's own files.

## Needs from the kit

3 (`autoFocus`) is met; the app does not use it yet.

1. **The test stand-in for files should refuse an answer of 1 MiB or more**, as a.cloud does. Tests were green while the real reading failed.
2. **Larger touch areas on phones.** Filter buttons are 32 px high, the switch to tiles 28 px, the boxes for choosing react on about 24 px. The aim is 44.
4. **A bar at the lower edge of a phone.** For the one or two buttons of what is open, with the usual distance to the edges. Today I build it from a `Row` with two `Spacer`s below a `Surface` in a `fill` page.
5. **An icon "camera" and one "crop".** The page uses `picture` and `margins` until then.

## Checked and not checked

Checked for step 1: 33 tests against a real PostgreSQL, 9 page tests, clippy, `acloud-plugin check` and `package`; by hand in Chromium at 1440 and 390 px, light and dark, German; search, opening and closing with the keyboard alone.
Not checked: Firefox and Safari, a real phone, real scanned paper, the English page by eye, 10,000 real documents, two people at once in the real a.cloud (the tests cover it), documents in other languages.

## Next

Your second reading. The design for **Together (10)** is written and waits for your answer: [documents-together.md](documents-together.md), eight questions at its end. Nothing of it is built. The API (14) goes on when needs 12 and 13 are decided.
