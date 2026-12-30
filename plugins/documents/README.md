# Documents

Finds every document of a person by the words in it: PDF, pictures and Office files, scans too. The files stay in Files; the app is an index beside them. Yardstick: paperless-ngx.

## How it is built

- `src/source/` is where the files come from: folders a person picked, walked by the permanent part `walking` and kept up to date by the events of Files. Another source, such as "all my PDFs", takes its place here only.
- `src/queue/` reads one document after the other in the permanent part `reading`. It counts a try before it begins, goes on at the page where it stopped, and sets aside what fails three times, with the reason.
- `src/pdf/` takes text and pictures out of a PDF, `src/reading/` finds the lines of a scanned page and hands them to the engine one by one.
- `src/format.rs` says what kinds are read, `src/opened.rs` opens any of them the same way. `src/pictures/` reads JPEG, PNG, TIFF and WebP, `src/office/` the words of Word, Excel, PowerPoint and OpenDocument files. Large pictures are unpacked in pieces with pauses.
- `src/facts/` finds sender, kind, day, amount and number in the text.
- `engine/` builds Tesseract from pinned sources with checksums. It is part of the server component, so nothing leaves the server.
- `src/shelf/` is what the page shows: words, filters, passages, tags and views. Every row is checked against the rights of the person before it is shown.
- `src/inbox/` is what happens to new documents: the inbox folder with its folders as tags, taking files in, setting aside, taking a confirmation back.
- `src/filing/` says where a document would lie in Files and what it would be called, by the pattern of the person. It moves nothing, so the page does not offer it yet.
- `src/programs/` answers programs made for paperless-ngx under `/documents/api`, by the public description of that API. It has no rules of its own: it calls what the page calls. Numbers are counted per person. It is switched off: the feature `programs` and a path `/documents` in `plugin.toml` turn it on; its tests run with `cargo test --features programs`.
- `src/assistant.rs` holds the tools for assistants. They are built only with the feature `assistants`, which is off; their tests run with `cargo test --features assistants`.
- `page/` is the page, made of the kit alone. `surface/paper.ts` draws the PDF beside the fields with the view engine of `kit/pdf`, `surface/scan.ts` turns photographed pages into a PDF; `engine/engine.sh` copies it from the PDF app into `surface/assets/`, which is not in git.

Limits: 30 MB and 500 pages for a file, 0.9 million dots for WebP and 3 million for progressive JPEG, 60,000 bytes of text for a page, 20,000 documents for a person. What a person noted is kept hidden for a year when a file goes away or may not be read any more; its text and preview go at once (`src/source/gone.rs`). Asian scripts whose letters are not packed into the PDF give no text. Scans are read with the German model, which reads English too.

What the first version cannot do yet: [limits](docs/limits.md).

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

Tests of the server part need a PostgreSQL, its address in `DATABASE_URL`:

```bash
acloud-plugin test
```

```bash
npm test
```
