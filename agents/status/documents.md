# Documents: status

Branch `app/documents`, folder `plugins/documents`. Written 2026-12-29. **The proof of the text recognition is done. Step 1 is being built.**

## To decide by the lead

1. `build.sh` does not know the app yet. It needs `documents` in its list, and one line that runs `plugins/documents/engine/engine.sh` before the build, as for Office. `.release-please-manifest.json` needs a line as well. All three are outside what I may change.
2. Size to deliver: about 2.0 MB of program for the recognition and 1.5 MB of language model, inside the server part. Nothing over 5 MB is planned.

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

- I built the search for lines while looking at the first 12 pages, so 99.7 % flatters it. The honest number is the 96.6 % on the 8 fresh pages. There it loses tables with frames on grey paper (80 % on that page) and white writing on a dark bar. Both are being worked on.
- `ocrs` with its own model: 71 % on the same lines. It has no ä, ö, ü, ß, and its model is CC-BY-SA-4.0. Out.
- The German model reads English nearly as well as with the English one added (92.9 against 93.1 % before cleaning), so only one is packed. Other languages are not tried.
- Without cleaning, a grainy grey page is read at 26 % and takes 47 s. With it: 100 %.
- What is still misread is mostly short codes (DE02, E90, WH1) and foreign letters (Zoë, Ayşe).
- Taking the picture of a page out of the PDF (`hayro`, MIT or Apache-2.0): 0.02 to 0.05 G for black and white, 0.25 to 0.58 G for grey, 0.46 to 1.03 G for colour at 200 and 300 dpi. **Colour at 300 dpi is just over the limit.** Reading the brightness alone should bring it down to the grey numbers; not proven yet.
- Memory of the chosen way in the browser rose to 108 MiB over 12 pages, because my test page never gave the pictures back. One page needs 33 MiB.

**1,000 and 10,000 pages: calculated, not measured.** a.cloud lets the permanent part of one app compute half a second per second, so half of one core stays free for others by design. At about 2 s per page with cleaning that is 4 s of waiting per page: **1,000 scanned pages in about 1.1 hours, 10,000 in about 11 hours.** PDFs that already carry text need no recognition. How quick the server stays for others is measured in the real a.cloud with step 1.

The pages: German and English letters, invoices with tables, small print; crooked by up to 3.1°, grey and grainy, 200 and 300 dpi, two phone photos. All made by me with invented names, see `plugins/documents/proof`. **Not tried: real paper, real scanners, handwriting, stamps.**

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
- **Search.** PostgreSQL full text over the pages of this person, with the passage and the page.
- **Previews.** Drawn by the cloud from the file itself, with the rights of the person. The app stores none.
- **Proposals (step 2).** Counted from the person's own confirmed documents, kept per person, marked until confirmed.
- **Never in the log:** names, text, search words. Only numbers and kinds of failure.

## Needs from the core

1. **A pause inside long computing.** The permanent part gets a new computing budget only when it waits for something. One long piece of work from a library, such as unpacking a 600 dpi picture, cannot be cut from outside. Smallest general form: a function `acloud::service::breathe()` that counts as a wait, gives the budget back and keeps what arrived meanwhile. Until then such pages are named as "too large to read".
2. **Which of these files may this person still see?** One call for up to some hundred numbers. Today it is one call per file, so counts and lists of senders rely on news that can be a minute late.
3. **"This app may read all my PDFs"**, as planned.
4. **More than 64 MiB for one piece of background work**, or reading a file in parts during recognition. The size at which a scan becomes too large is not measured yet.

## Needs from the kit

Nothing yet.

## Checked and not checked

Checked: everything with a number above, by programs in `plugins/documents/proof` and test programs that are not in the branch.
Not checked: a run inside a.cloud, Firefox and Safari, a phone, documents in other languages.

## Next

Step 1: the engine as a script with checksums, the queue, the list, the search. Then 500 mixed PDFs in a real a.cloud.
