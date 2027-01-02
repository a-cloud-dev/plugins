# Known limits

Needs a.cloud 0.8.4 or newer.

## Files

- PDF, JPEG, PNG, TIFF, WebP, and Office files as `docx`, `xlsx`, `pptx`, `odt`, `ods`, `odp`. Not HEIC, and not the old `doc`, `xls`, `ppt`.
- Up to 30 MB and 500 pages for a file, 20,000 documents for a person.
- WebP up to 0.9 million dots, about 950 by 950. JPEG saved as "progressive" up to 3 million dots. Other photos and scans up to 50 million dots, TIFF up to 36 million.
- Files with a password are listed and not read until the password is removed.
- A photo in which no words are found is left out, except in the inbox folder.

What could not be read is listed under "Not read" with the reason.

What a person noted (sender, tags, fields, notes) outlives the file for a year: a file or folder that comes back from the bin, or a right that comes back, has it again. Until then nothing of it is shown, and its text and preview are deleted at once. The year does not run while a person can open none of their files, for example because they are switched off. It does not run either once a person reads nothing in the app any more, neither a folder nor all PDFs: a.cloud does not tell the app whether the person or an administrator ended that, so the notes stay until the person reads something again or is removed. Only taking a folder out in the app itself deletes what was noted there right away, unless all PDFs are read. At 20,000 documents the ones already there stay, new ones are not taken in, and the page says so.

## Reading

- Scans are read in German and English, and in up to seven more languages an administrator switches on. Each one makes reading slower. PDFs and Office files with text of their own can be in any language.
- One scanned page takes about two to three seconds of computing with one language. As the app uses at most half of a processor for it, a thousand scanned pages take about an hour (calculated, not measured).
- Sender, kind, day, amount and number are proposals until a person confirms them. In 60 letters written for the test, 41 of 60 senders were right.

## Working on pages

- Files enclosed in a PDF, such as the data of an electronic invoice, go with its first page. If that page is left out, the app names them and asks before it saves. It also asks when bookmarks or a signature would not come along.
- When pages are split, joined or left out, page names, the structure for screen readers and the description of the file do not come along. An electronic invoice keeps its data then, but may no longer be recognised as one by a strict checking program.
- To leave no picture of a removed page behind, pages that share pictures with it are looked through. Above about 13 MB of page descriptions, some 500 very dense pages, the app refuses and asks to take fewer pages.
- When a file is split, its first part becomes the new version before the other parts are written. If a part cannot be written, the file gets all its pages back. An app cannot delete files, so parts already written stay beside it, and the page names them. If the file does not get its pages back either, the page says that too: they are in its earlier version in Files. If the server stops in between, the missing pages are in the earlier version of the file in Files.
- Files whose author locked changes are refused.

## Notes

- Up to 5,000 letters for a note, and 100 notes or about 100,000 letters for a document, whichever is reached first.
- Programs made for paperless-ngx get the first 2,000 letters or so of the notes in a list, and all of them with the document itself.

## Download

- Up to 2,000 documents and 200 MB at once, and about 8 million letters of notes and fields.

## Not there yet

- Moving and naming files by rule. Where a file would go is only proposed.
- Sorting a folder together with others: each person has their own senders, kinds, tags and notes.
- Taking over from paperless-ngx.
