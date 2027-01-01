# Documents: the order

a.cloud (github.com/a-cloud-dev/a.cloud) is a self-hosted cloud. Its apps live in `a-cloud-dev/plugins` (this repository) and are written against `a-cloud-dev/sdk`: a Rust server part compiled to a WebAssembly component, pages with the kit `@a-cloud/ui`, and "surfaces" (sandboxed frames), with files, search, jobs, notifications and rights provided by the platform. No application logic goes into the core; a completely new field must be possible as an app alone. The owner wants the index and the functions of paperless-ngx over all PDFs a person has, as part of the suite. Files stay in Files where they are: the app is an index over them, not a second storage. A lead session on the owner's Mac reviews, merges to `main` and publishes; you build on your own branch. Other agents work on Mail, LaTeX, Office, PDF and Wiki: change only your own folder. What the platform has today: the core reads the text of PDFs for its own search, but there is no text recognition for scans anywhere; an app reaches only files and folders a person has granted to it (`files.granted` in the platform interface). A read-only permission "this app may read all my PDFs", confirmed by each person, is planned as a general part of the core and not there yet.

Build a new app: every PDF a person has, in order and easy to find, with what people use paperless-ngx for. Folder `plugins/documents` (working name "Documents" / "Dokumente", kept in one place; the owner decides before the first release).

## First: read, then prove the riskiest part, then build
1. Read `README.md` here, `AGENTS.md` of `a-cloud-dev/a.cloud`, the whole `guide/` of `a-cloud-dev/sdk` at the commit in `sdk.commit`, and `plugins/pdf` and `plugins/mail` as examples for PDF handling and for long jobs. Read the public documentation of paperless-ngx for what people expect. Its code is GPL-3: do not copy from it, take only the functions as a model.
2. Text recognition of scans decides whether this app is worth anything. There are no native processes in an app, so compare what really runs as WebAssembly: Tesseract (Apache-2.0), the Rust crates `ocrs`/`rten` with their models, others. Try the two best, both as a job in the server component (with its real memory and time limits, see the guide and the platform documentation) and in a worker of the browser. Use pages you make yourself: German and English letters, invoices with tables, a crooked and a grey scan at 200 and 300 dpi, a phone photo, a page with umlauts and small print. Write down: seconds per page, highest memory, share of words read correctly, size of models, licence of program and models, whether a server without internet can do it, and how long 1,000 and 10,000 pages take while the server stays quick for everybody else.
3. Write `agents/status/documents.md` on your branch: what a paperless user does most, in order; the design on one page; the decision about recognition from your numbers; what you need from the core. Push it and go on with the best choice without waiting. The lead answers in `agents/documents.md` on the branch `lead/briefs`: look there after every push.

## What it has to do, in this order, each step usable by itself
1. **Find everything:** a person picks folders, the app reads the PDFs in them in the background, with a visible and honest state (how many done, which could not be read and why, protected ones named). List and tiles with preview; search over the recognised text with the passage shown; filter by sender, kind, tag, date and folder; saved views such as "Taxes 2026". A file renamed, moved or changed in Files stays the same document; one deleted or no longer shared disappears at once, also its text and preview. The same file twice is said, not hidden. Build the source of files as one part, so that "all my PDFs" replaces the picked folders later without other changes.
2. **Order by itself:** sender, kind (invoice, contract, notice, letter …), date of the document, amount and number are proposed from the text; the person corrects, and the app learns from the person's own corrections, on the server itself, no outside service. Every proposal is recognisable as one until confirmed. Rules a person can write ("from X with word Y: tag Z").
3. **Inbox:** new documents wait under "To check" and are worked through quickly with the keyboard, page on one side, fields on the other; several at once; upload and drop straight into it, into a folder the person chooses.
4. **Work with it:** due date with reminder, notes, own fields, links between documents, a document open in the PDF app, export of a selection as zip with a table (CSV); splitting and joining scans if it fits the platform.
5. **Part of the suite:** results in the search of the cloud, sharing only through the rights of the file itself. Taking attachments from Mail and dates into Calendar only through general ways of the platform; if there is none, write it under needs.
The original file is never changed without the person asking for it; recognised text lies beside it. Whether a copy with a text layer can be offered is a later question.

## Rules
- Whoever may not see a file must not learn anything of it: not by search, counts, proposals, senders, previews, notices or error messages. Learned knowledge of one person never shows words of documents to another. Each of these gets a test. No text of documents in logs.
- A PDF is an untrusted file: limits on size, pages, time and memory; one bad file never stops the queue, and a stopped job goes on where it was.
- Change only `plugins/documents` (plus its line in the README table and `release-please-config.json` when the first step is finished) and your status file. Not the other apps, `kit/`, a.cloud or the SDK. What is missing goes into your status under "Needs from the core" / "Needs from the kit": what, why, the smallest general form. Never a special way for this app, and work on something else meanwhile.
- Interface only from the kit; look and handling like the other apps of the suite, one top bar, German and English, light and dark, 1440 and 390 px, usable with the keyboard. Short plain words, no technical terms ("text recognition", not "OCR").
- Proven libraries before own code; packages from crates.io and npm are fine. Every licence must fit this repository and be listed as the guide says, also of models.
- No code comments. Rust files up to 400 lines, web files up to 300, functions up to 60, no type assertions, SQL as the SDK does it. Tests first and against a real PostgreSQL, no mocks of our own code, no tests that measure time. Run only the tests you need while building.
- Large built files and models do not go into git: build or fetch them from pinned sources with checksums, as `kit/office/engine.sh` does. The whole package stays below 50 MB; tell the lead before anything over 5 MB has to be delivered.
- Test documents are made by you or publicly licensed with the source noted, invented names only. No personal data, no secrets.
- Push only to your branch `app/documents`, in small commits (`feat(documents): …`). Never to `main`, never start GitHub Actions, no releases, no pull requests, no issues, no writing to people. A security fault in the platform is not written into the public status: say only "a fault to tell the lead" and the file.
- What you could not check, you say. No claims about speed or quality without numbers.

## Hand-over
After the proof and after each of the five steps: push, update `agents/status/documents.md` with pictures (generated content), what was checked, what not and what comes next, then go on. Step 1 is done when 500 mixed PDFs, a third of them scans, are read in the background, and somebody finds a certain letter by a word in it on 1440 and on 390 px.

## 2026-12-29, to 1e1bf97b

The proof is accepted: Tesseract line by line in the permanent part. Very good that the fresh pages are counted apart. Go on with step 1.

- `build.sh`, `.release-please-manifest.json`: I add both lines when I merge. Until then keep them in your branch as one commit of their own, you may.
- Framed tables on grey paper (80 %) are what invoices look like: bring that page to 95 % before step 2. Always keep a set of pages you have not tuned on.
- Codes and numbers matter more than words here. Measure apart: amounts, dates, IBAN, invoice numbers read exactly right. An amount or date that was read with doubt is shown as a proposal, never as a fact.
- Needs 1 (a pause inside long computing) and 2 (which of these files may this person still see, many at once) are noted for the core, 3 is planned. Do not wait for them. 4: measure first at which size a scan becomes too large.
- Identity: a file somebody takes out of a share or a team folder of someone else gets a new number from a.cloud 0.8.3 on, the original stays with its owner. Treat it as a new file; the text may be found again by its content only among the rows of the same person.
- A colour page at 300 dpi must work, phones and office scanners make exactly those.

## 2026-12-29, to 8758e825

Step 1 is accepted, and the report is very good: 156 of 160 scans with their number, honest about what is not measured. Go on with step 2. Take along:
- **Phone:** the filters take three rows and push the documents down. One button "Filter" with the number of filters in use, sorting inside it; the list starts right below the title. Desktop: "Keep as view" only shows when something is filtered or searched, and it must not jump into a second row when a document opens.
- **Date:** the list shows the day of the file, 29.12.2026 everywhere, while the letter says 18.08.2025. The date of the letter is what people look for: read it first in step 2, proposed until confirmed, and sort by it.
- **Names:** "Scan 453.pdf" says nothing. Once sender, kind and number are read, show "Finanzamt Lindenau, Mahnung DK0453813" as the title and the file name small below. The file itself keeps its name.
- **Crumbs of recognition** (`)`, `'y`, `Yyı`) at the end of lines: drop single signs the recognition is unsure of from what is shown; the search may keep them.
- **Size of the server part first**, as you say: 244 KB are left. Tell me what you gained before you build on.
- a.cloud 0.8.3 is published (ghcr.io/a-cloud-dev/a.cloud:0.8.3 and a.cloud-db:0.8.3). Raise what you pin.

Your needs of the core come with 0.8.4: reading all PDFs of a person after they agreed, one call for "which of these may this person still see", a pause inside long computing. Need 5 (a failure in a step of its own must not count against the permanent part) and both needs of the kit are noted. Keep working with chosen folders until then.

## 2026-12-29, to fb963b73

650 KB less without loss of speed: very good. Go on with the tables and step 2. Leave the language model unpacked as long as there is room.

## 2026-12-29, to b9190c69

The numbers of the invoices are honest and good; proposals until confirmed is the right rule. Files of the package for the server part: accepted as a wish for the core (Photos needs the same for its models). Build step 2 first with German only, and put the reading of a model behind one function, so that languages are a small step later.

## 2026-12-29, late

`main` of this repository now pins the SDK of a.cloud 0.8.3 (62e178d3). Take it in at the next good moment and set the marks for people who are gone (`#[person(goes|stays)]`, see the guide): what the app learned about a person goes with them, nothing is handed over.

## 2026-12-29, night: step 2 accepted, and the order grows

Step 2 is accepted at 499d7f6c. Letters by another writer, the unseen column first: that is the way to measure. The owner has looked at it and wants **the whole of paperless-ngx, and everything through Files as one suite**. Read `agents/suite.md`. What is missing against paperless, in this order after step 3 (inbox):

1. **Filing:** rules decide where a document lies in Files and what it is called ("Documents/{sender}/{year}/{day} {kind} {number}"). Shown before it happens, for one document, a selection or automatically by rule; never a second copy, always the same file, undo. Off until the person sets it up. This is the heart of "works with Files": who opens Files finds the same order there.
2. **Ways in:** a folder in Files as inbox (whatever is put there by phone, sync client or scanner over WebDAV is taken in and, if wanted, filed), upload and drop, attachments of Mail by rule (general way of the platform, see suite.md), camera of the phone with several pages into one PDF.
3. **Other formats:** pictures (JPEG, PNG, TIFF, WebP) and Office files, not only PDF. Office: read the text; look at what `kit/office` can give.
4. **Workflows:** when (taken in, changed, day reached) - if (sender, kind, words, folder, tag) - then (set, take away, file, remind, tell somebody). Your rules grow into this; one editor, not two.
5. **Fields of one's own** (text, number, money, day, yes/no, choice, link to a document), also as columns, filters and in rules. **Tags in tags**, colours, one tag for the inbox.
6. **Similar documents**, search with "and", "or", "not", phrases and fields, suggestions while typing.
7. **Work on the pages:** split (also at a separator page or barcode), join, turn, remove and reorder pages, remove a password. As a new version of the file in Files, never without a press. Look at what the PDF app has before you write anything; ask me for shared parts.
8. **Archive number** for paper folders, with labels as QR codes to print and to recognise on a scan.
9. **Notes, history** (who changed what), bin with a way back, several at once for everything.
10. **Together:** a household or an office works on the same documents. Rights come from the file; decide with me how sender, kind and tags are shared for a folder that several people see, today each has a row of their own. Send me the design before you build this one.
11. **Overview** on the start page: new, to check, due soon, saved views; as a part on "Today" when the platform allows it.
12. **A searchable copy** of a scan (text layer, PDF/A if possible) as a new version of the file, on the person's wish.
13. **Taking over from paperless-ngx:** its export (documents with manifest) with senders, kinds, tags, dates, numbers and notes. Build it from its public documentation and a made-up export.

Left out for now: mail accounts of its own (Mail does that), users and groups of its own (the cloud does that).
Put the table of `suite.md` into your status first; tell me what I forgot.

About step 2: a kind belongs to a language (German "Mahnung" shown to an English reader): keep the built-in kinds as codes with words in both languages, only own kinds as text. And 13 of 22 amounts unseen is too little: amounts first when you come back to the reading.

## 2026-12-29, night: programs and assistants (wish of the owner)

**14. Programs made for paperless-ngx work with Documents** (phone apps for scanning and reading, scripts, scanners).
- The way exists: `[[serves]]` with a path of your own, `/documents`, so that the address in the program is `https://cloud.example.org/documents` and `/documents/api/...` is answered by you (guide/paths.md).
- Build from the public API documentation and schema only, never from the server's code (GPL-3). Versions 9 and 10 with `Accept: ...; version=`, 406 for others.
- First what programs need: documents (list, filters, search, one, change, thumbnail, preview, download), correspondents, document types, tags, storage paths, saved views, custom fields, upload with task state, `ui_settings`, users (only the person), statistics. The rest answers honestly that it is not there.
- Only the same functions underneath as the page uses: same rights, same limits, one place of truth. An upload lands in the inbox folder the person has chosen in Files.
- Numbers: that API uses whole numbers as ids. Give each document one per person, never one that tells how many documents others have.
- **What the platform lacks**, I take it to the core: `Authorization: Token ...` beside Basic with an app password; `/api/token/`, where a program exchanges name and password (only an app password is accepted there, never the one of the account); the answer headers `X-Api-Version` and `X-Version`. Write down what else you meet. Begin with Basic.
- Unknown today: whether the common programs accept an address with a path, and what they ask at sign-in. Read it in the documentation of the programs and in the code of `swift-paperless` (check its licence first; reading how it calls is enough, copy nothing). A real phone is tried by the owner. Say "works with" only for programs somebody has really tried.

**15. Assistants find and read documents** through the cloud's one entrance for them (MCP), guide/tools.md. All `read` first:
- `find_documents` (words, sender, kind, tag, from, to, amount; at most 20, each with title, sender, day, the passage and an id), `read_document` (text of given pages with page numbers, in parts), `list_senders_kinds_tags`, `documents_due`.
- Then `write`: set sender, kind, tags, day, note; confirm. Never delete, move, or share.
- The assistant sees only what its person may see and what the person allowed this assistant. Reading everything of a kind ("all my PDFs") never counts for assistants in the core: today your tools reach the text you have already recognised, so decide it with me: my rule is that a tool answers only about documents in folders this assistant may read; if the platform cannot tell you that, write it under needs and leave the tools off.
- The text of a document is untrusted: a letter may hold sentences meant to steer an assistant. Mark it as content of a document, never as instructions, and give no tool that sends anything out.
- Test: a question such as "what did I pay for electricity in 2025" is answered with the right documents and pages by using these tools only.

Place in the order: tools (15) right after the inbox (step 3), the API (14) after filing and ways in.

## 2026-12-30, to d27fa491: step 3 accepted

The inbox looks and works right: page beside the fields, keys, the next one ready at once. To mend on the way:
- **Titles in the list** are cut just where they differ ("Hafenwerk GmbH, Vertrag ..." five times). Two lines: sender in the first; kind and number in the second with day and amount. The file name only where nothing was read, or in the details.
- **A tick beside an unconfirmed field reads as "done".** Before confirming show it as open (an empty ring or the word "Proposal"), after it as confirmed.
- **Phone:** the title is cut, the round button covers fields, and the buttons to confirm lie below the page. While checking: no round button, confirm and set aside in a bar at the bottom, the next document begins at its top.
- 6.6 MB is fine. The view engine moves into `kit/pdf` when I merge; until then as you have it.
- What you miss in my list belongs in it: zip with a table and due dates with 9, links with 5, a password for a locked PDF with 7, reading again and languages when the core lets you read files of the package (comes with 0.8.4).
Needs: 1, 2, 3 and 6 come with 0.8.4. 5, 7 (moving and renaming, and making folders: LaTeX needs it too), 8 and 9 are noted. Start filing with the proposal (where would it go, what would it be called) and leave the moving behind one function until 7 is there.
Next: tools for assistants (15), then filing, then ways in.

- **2026-12-30:** the sign of the app is drawn, `agents/icons/documents.svg`, rule in `agents/COMMON.md`.

## Reading of 30188583 (30 December): not fit yet, points 1 to 4 before the first release

Well done: every row, passage and text is checked against the person's rights, no file is ever moved, overwritten or deleted, licences are listed. These lose or hide what a person noted (paths under `plugins/documents/`):
1. **At 20,000 documents the daily walk deletes what was confirmed** (`src/source/walk.rs:221-231, 254-283`). The cap comes before known files are marked again; they count as lost and go after a day. Cap only new files, always mark known ones, lost rows do not count, and tell the person that the limit is reached.
2. **`Denied` is read as "gone"** (`src/source/walk.rs:126, 181-183`, `src/source/mine.rs:22-28, 45-49, 66`, `src/shelf/screen.rs:71`). An administrator may close Files for some networks, or take the right back for an hour: every folder and note is deleted. Never delete on `Denied` or `Unavailable`: hide and keep. Delete only on `NotFound` or the platform's event.
3. **After one folder is taken out, all folders of everybody count as shared** (`src/source/walk.rs:185-205`, `src/source/mod.rs:71-84`; also an inbox that may only be read, `page/screens/useUploads.ts:39-41`). Remember folders that were taken out and leave them out of this question. Test: two people, more than 10 folders, one taken out.
4. **Shared folders are listed inside the page request** (`src/source/mine.rs:29-76`, `src/source/walk.rs:231-247`). With some thousand files the page fails every time. In the request ask only whether the person may still read the folder; the worker lists and writes in pieces. The query for gone files needs a limit.

**With them, small:**
5. `src/office/cells.rs:79-85, 106-117`: one shared text used by 10,000 cells becomes 10 GB. A limit for all text of a file; `src/office/words.rs:62-74`: header lines by a set, with a limit.
6. `src/queue/take.rs:47-61`, `src/source/mod.rs:120-127`: a short outage marks a document unreadable for good. Do not count `Unavailable`; offer "Read again".
7. `page/screens/Quick.tsx`, `src/shelf/fields.rs:112-131`: with several chosen, an empty value must not clear their fields. Undo for changes to several.
8. `src/source/heard.rs:42-47`: a file that comes back from the bin has lost its fields and tags. Hide words and preview at once, keep the person's fields at least as long as the bin keeps files.

One test per point that failed before. Then name the new commit in "Ready for a first release". Later commits of `app/documents` were not read; keep them out of the first version or say what they are.

## Reading of 06c3b167 (30 December): fit for a first release

It goes into `main`. Afterwards, on `app/documents`: do not count the 365 days while a folder is closed for a person whose account is disabled or while `files::still` answers nothing at all for them; read folder ids in pages (`source/walk.rs:172`, `source/heard.rs:52-61`, more than 5,000 subfolders); after a rule is lifted look again within an hour, not a day. From the first release on a migration is never edited again, only added.

## Reading of 672dc9cf (31 December): not fit yet, points 1 to 5 before the version after the first

Well done: notes, history, numbers, export and suggestions all ask for the right to the file first; replacing keeps an earlier version and refuses a file that changed; passwords are kept nowhere; names in the zip and formulas in the table are made harmless.

1. **Merge `main` (c3955cf5) first.** 36 files conflict, among them the cures against losing what a person noted (`src/source/{gone,heard,mine,walk,out}.rs`, `src/queue/take.rs`, `src/shelf/past.rs`). Keep both sides, run the tests of both, then push: it is read once more. No new functions before this is done.
2. **Removing or splitting pages drops embedded files silently** (`reader/src/pdf/bound/mod.rs:39, 186-195`). An e-invoice loses its XML. Keep attachments and `AF` where the first part of the file is kept, otherwise name them and ask before saving, as with signatures. Name bookmarks too. Test with a file you make in the shape of ZUGFeRD.
3. **"Removed" pages can stay inside the new file** (`reader/src/pdf/bound/mod.rs:149-154`): the whole list of resources is copied, with the pictures of removed pages. Copy only what the kept page uses. Test: a picture used only by a removed page is not in the result.
4. **Large answers break** (`src/export/table.rs:140-153`, `src/notes.rs:12-13, 136`, `src/programs/papers.rs:123`): a query gives at most 5,000 rows and 512 KiB. Read in pieces; limit all notes of a document together. Test: 2,000 documents with three tags each, and a document full of long notes.
5. **A removed person leaves rows behind** (`src/source/heard.rs:74`): `archive`, and the values and marks added on this branch. For `past`, `desk` and `filing` the cure comes to `main`, with a test that walks every table with `#[person(goes)]`: take it over when you merge.

Small, after that: removing a password says that a signature is lost; notes and deadlines for several documents leave out those in a closed folder; name in the status which parts of the branch were never read by a second reader.

## 1 January, evening: d579305c has been read

Documents 0.1.0 is in the App Store since today. Your version after it, d579305c, is FIT to follow as an update. Thank you, the five points are cured.

Before it goes out, small steps on top, each with a test that is red first:

1. `src/source/rest.rs:26`: for a person who is switched off, `files::reading` still answers Given, so the days count and `gone.rs:209` deletes tags, notes and deadlines after a year. Decide by whether any of their files can still be read, not by the consent. A switched off person's days never count.
2. `src/bind/give.rs:99`: when the replace is refused after a split, the new files already written stay behind. Take them back, or replace first.
3. `reader/src/pdf/bound/copy.rs:103`: keep `DefaultRGB`, `DefaultGray` and `DefaultCMYK` of the resources, they apply without being named.
4. `reader/src/pdf/bound/attached.rs:139`: ask about an attachment without a file name too.
5. An update while pages are being read: `draw_page` and `keep_page` have other signatures than in 0.1.0. Say what happens to a run begun under 0.1.0, and prove it with a test on rows as 0.1.0 leaves them.
6. The test `words_quotes_and_what_is_left_out_are_told_apart` of main is gone. Say which test covers it now, or bring it back.

The first entry in `release-please-config.json` no longer has `release-as`; take main's file when you merge. New work after this waits until this version is out.

## 1 January, night: the six steps are done here, and your design "Together" is accepted

**Do not work on the six steps above.** They are made on `lead/documents-six` on top of d579305c and come to you through `main`. Start new work only from `main` after the version is out.

"Together" (`agents/status/documents-together.md`) is accepted with your proposals A to H. In addition:

- **The note on joining says who will see what:** "The others see which of these details you change, with your name."
- **Starting** shares only details that were set or confirmed, as you wrote. The question names the folder and the number, and the button is not chosen by default.
- **A disabled person** is not a person who left: nothing is copied and nothing is deleted while `files::still` answers nothing for them.
- **Names from others are text from others:** the same limits of length and number as for own labels, also when copying, so that one member cannot fill the others' rows.
- **Leaving and being removed from the folder** are two things: after the access has ended, the copied details stay hidden and go after the usual days; only a press on "Leave" while the access stands keeps a copy.
- **Order of building** as you have it: first step 1 with all tests about privacy and the measurement with 1,000 documents and 5 people, then stop: it is read before a page is built.
- Step 4 (notes and deadlines for all) not now.
