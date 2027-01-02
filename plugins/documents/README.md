# Documents

Finds every document of a person by the words in it: PDF, pictures and Office files, scans too. The files stay in Files; the app is an index beside them. Yardstick: paperless-ngx.

## How it is built

- `src/source/` is where the files come from: folders a person picked, walked by the permanent part `walking` and kept up to date by the events of Files. `reach.rs` is the second source: all PDFs of a person who agreed to it, as a place with the folder `*`. What also lies in a chosen folder belongs to the folder. `sight.rs` asks what may still be seen, for both.
- `src/queue/` reads one document after the other in the permanent part `reading`. It counts a try before it begins, goes on at the page where it stopped, and sets aside what fails three times, with the reason.
- `reader/src/pdf/` takes text and pictures out of a PDF, `reader/src/reading/` finds the lines of a scanned page and hands them to the engine one by one.
- `reader/src/format.rs` says what kinds are read, `reader/src/opened.rs` opens any of them the same way. `reader/src/pictures/` reads JPEG, PNG, TIFF and WebP, `reader/src/office/` the words of Word, Excel, PowerPoint and OpenDocument files. Large pictures are unpacked in pieces with pauses.
- `reader/src/facts/` finds sender, kind, day, amount and number in the text.
- `engine/` builds Tesseract from pinned sources with checksums. It is part of the server component, so nothing leaves the server.
- `src/languages.rs` holds the switches and reads again what was read without a language.
- `reader/` is a package of its own because it calculates a lot: it is compiled for speed, the rest for size. A profile for the package `documents` itself must not be added: Cargo then forgets to strip the names, and the component grows by 1.6 MB.
- `src/search/` reads what is typed: words, phrases, `oder`, `-`, brackets and fields. `tree.rs` makes a tree of it, `meant.rs` a table of all answers for at most 12 parts, and one query looks it up. It also completes what is typed and finds similar documents.
- `src/shelf/` is what the page shows: words, filters, passages, tags and views. Every row is checked against the rights of the person before it is shown.
- `src/inbox/` is what happens to new documents: the inbox folder with its folders as tags, taking files in, setting aside, taking a confirmation back.
- `src/rules/` is when - if - then: `keep.rs` saves a rule, `fit.rs` finds what fits, `follow.rs` sets or proposes, `days.rs` watches the days, `tell.rs` sends the notices from their own queue. A rule works once for a document, for "changed" once for each version.
- `src/own/` is the fields of one's own: what they are, their values in one plain form, how they are asked for, and links between documents.
- `src/filing/` says where a document would lie in Files and what it would be called, by the pattern of the person. It moves nothing.
- `src/programs/` answers programs made for paperless-ngx under `/documents/api`, by the public description of that API. It has no rules of its own: it calls what the page calls. Numbers are counted per person.
- `src/assistant.rs` holds the tools for assistants. They are built only with the feature `assistants`, which is off; their tests run with `cargo test --features assistants`.
- `page/` is the page, made of the kit alone. `surface/paper.ts` draws the PDF beside the fields with the view engine of `kit/pdf`, `surface/scan.ts` turns photographed pages into a PDF; `engine/engine.sh` copies it from the PDF app into `surface/assets/`, which is not in git.

It needs a.cloud 0.8.4.

Limits: 30 MB and 500 pages for a file, 0.9 million dots for WebP and 3 million for progressive JPEG, 60,000 bytes of text for a page, 20,000 documents for a person. What a person noted is kept hidden for a year when a file goes away or may not be read any more; its text and preview go at once (`src/source/gone.rs`). Asian scripts whose letters are not packed into the PDF give no text. What the app cannot do yet: [limits](docs/limits.md).

Languages of scans are settings of the administrator for the whole server. The German model, which reads English too, is always there; seven more are files of the package (`engine/models.sh`, from tessdata_fast 4.1.0 with checksums). With several switched on, each is tried on the four widest lines of a page and the two surest on twelve; the surest reads the page. Measured in the real a.cloud 0.8.4 at half a processor: about 2.5 s for a page with one language, 6 s with all eight.

## Working on it

The engine is built once; it needs `curl`, a C++ compiler and about 700 MB of space:

```bash
engine/engine.sh
```

```bash
npm install
```

```bash
acloud-plugin dev
```

`tests/sheets/make.py <scan> <folder> <French letter>` makes the test documents; `french.pdf` is the invented letter `proof/letters/kept/27.txt`, drawn at 200 dpi with noise. `left-by-0.1.0.sql` is what version 0.1.0 itself left in its tables after it was used with invented letters; only the times were replaced by `now()`, and two files were set back to the middle of being read.

Tests of the server part need a PostgreSQL, its address in `DATABASE_URL`:

```bash
acloud-plugin test
```

```bash
npm test
```
