# Known limits

Needs a.cloud 0.8.3 or newer.

## Files

- PDF, JPEG, PNG, TIFF, WebP, and Office files as `docx`, `xlsx`, `pptx`, `odt`, `ods`, `odp`. Not HEIC, and not the old `doc`, `xls`, `ppt`.
- Up to 30 MB and 500 pages for a file, 20,000 documents for a person.
- WebP up to 0.9 million dots, about 950 by 950. JPEG saved as "progressive" up to 3 million dots. Other photos and scans up to 50 million dots, TIFF up to 36 million.
- Files with a password are listed and not read.
- A photo in which no words are found is left out, except in the inbox folder.

What could not be read is listed under "Not read" with the reason.

## Reading

- Scans are read in German and English. PDFs and Office files with text of their own can be in any language.
- One scanned page takes about two seconds of computing. As the app uses at most half of a processor for it, a thousand scanned pages take about an hour (calculated, not measured).
- Sender, kind, day, amount and number are proposals until a person confirms them. In 60 letters written for the test, 33 of 39 amounts and 41 of 60 senders were right.

## Not there yet

- Moving and naming files by rule, workflows, own fields, notes, due dates, splitting and joining pages.
- Programs made for paperless-ngx, and taking over from it.
- Documents only from folders a person chose, not from everything in Files by itself.
