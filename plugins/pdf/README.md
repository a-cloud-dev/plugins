# PDF

Reads and changes PDF files where they are: in the Files of your a.cloud. Yardstick: Adobe Acrobat. What works, and how well, is in `SCORECARD.md`.

## How it is built

- `src/` is the server part: it opens files, saves them with `files::autosave`, keeps the list of last opened files and the place where each person stopped reading. It never looks into a PDF.
- `page/` is the start page and the frame around the editor.
- `surface/` is the editor. It runs in a sealed frame, the engine in a worker. `surface/pdf/session.ts` holds the open file, `host.ts` what the person sees, `panels/` the tools on the left, `rails/` the lists on the right, `layers/` what lies on a page.
- `surface/assets/` holds the two engine modules built from `../../kit/pdf`. The small one draws from the first page on. The full one is loaded quietly after the first page of a file that may be changed, and takes over with the first change.

Nothing inside a PDF runs or loads: the engine is built without a script machine, and the frame has no way to the network.

## Working on it

```bash
npm install
```

```bash
acloud-plugin dev
```

Tests of the server part need a PostgreSQL 17, its address in `DATABASE_URL`:

```bash
acloud-plugin test
```

```bash
npm test
```

The engine is built with `kit/pdf/build.sh`; see `kit/pdf/README.md`.
