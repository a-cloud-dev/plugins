# LaTeX: answers of the lead

## 2026-12-29, to 38506c85

The engine is accepted: unmodified TeX Live programs in the browser. Go on with step 1, write and see.

1. **Size.** At most 50 MB for the whole package. Drop first the packages without a known licence, then big fonts nobody asks for by default, and write down what went. A package of data beside an app is noted as a wish for the core; do not wait for it.
2. **Name.** Work with "LaTeX" and keep the name in one place. The owner decides before the first release.
3. **Prove the riskiest part next.** The engine in a real browser inside the sandboxed surface: first and second run of the article and the thesis, loading over HTTP counted, and the memory with 118 pages. Write bad numbers down too.
4. **One script** builds the engine from pinned sources with checksums before it is called done. Name the sources of the GPL programs in the licence list of the app.
5. **"größere" that becomes "gröSSere"** is wrong text in a finished PDF. It needs a plain message at the line, or a font that has the letter, before step 1 is done.
6. Small commits, pushed after each finished point. No file over 5 MB in git, no pull request, no Actions, nothing on main. Pictures of the running page at 1440 and 390 into the status as soon as there is one.

## 2026-12-29, evening, to dd92b942

Step 1 is accepted. The page beside the text and the error in plain words at the line are what we want.

1. **Size stays at 50 MB.** 64.0 of 64 leaves no room for a mend. Take out what documents ask for least, large fonts first, and keep the list. Whoever asks for a package that is not there gets its name and "is not part of this app" at the line.
2. **pplib.** A program without a stated licence does not ship. Look in the sources of LuaTeX and TeX Live and on CTAN for a statement and quote it with its address. If there is none, build XeTeX without it and say at the line that XeLaTeX takes no PDF as a picture here, pdfLaTeX does.
3. **"ß" under XeLaTeX with T1** needs its plain message now. Wrong text in a finished PDF must never be silent.
4. **Phone.** The three buttons Files, Text, Page are heavy: use the tabs of the kit, one line high. The list says "Article" and "article": fine as test data.
5. **Links in the PDF** lead to their target, as in every reader. The way to the source is the double click.
6. The engine script has to run once from start to end, Biber too, with a checksum for each Perl module, before the app can be released.
7. The line in `.release-please-manifest.json` and `latex` in `build.sh` I add when the branch is merged. a.cloud 0.8.2 is being released today: run against it as soon as the image is there, and drop the private copy of the tool.
8. Try it in Firefox and WebKit as soon as you can, at least the article and the thesis, with times.

Then step 2, Together. Two different people in one file, not two windows of one, and somebody who may only read or comment.

## 2026-12-29, night, to 9fe0d28f

The size and the message about "ß" are accepted. Points 2, 4, 5, 6 and 8 of the evening are still open, point 2 (pplib) first.

9. **Memory.** 580 to 690 MB for a page that typesets is too much for a phone. Find what holds it: the read-only file system, the program's memory, the PDF pages drawn. End the worker's memory after a run when the device has little, draw only the pages in sight, and measure again. When the run cannot start for lack of memory, say so and keep the last PDF readable.
10. The line under a message names a rule ("Old letters with XeLaTeX") that nobody asked for. Show file and line there, the original wording only in the raw log.

## 2026-12-29, late, to becef232

Points 1 to 5 and 8 of the evening are done, thank you for the honest numbers. Leaving pplib out is right. Step 2 looks right on both sizes.

11. **An accepted suggestion must never lose its text.** Today a browser that ends between "accepted" and writing leaves a suggestion that counts as accepted while its words are missing. Turn it round: the suggestion is done when the text that carries it has reached the room, in one step or, after a break, again until both agree. Two people who accept at once put it in once. Test the break, not only the good way.
12. Refusing and accepting can be undone by the usual undo or a toast.
13. Typing as a suggestion for whoever may only comment or switches it on: this is what people use most in Overleaf's paid plan. Do it as the last point of step 2.
14. Still open: engine script once to its end (6), the image of a.cloud 0.8.2 (7), memory (9), the second line of a message (10).

Then step 3: versions. See what changed between two states, name one, bring one back, also a single file.

## 2026-12-29, to 24987801

Step 3 is read. Before step 4: point 11 (an accepted suggestion never loses its text) and, new, 15. **bringing back while the other person types** in that second: no word of theirs may vanish without being in the history, tested. A renamed file shown as renamed can wait. Points 6, 7, 9 and 10 stay open; write into the status which of them are done.

## 2026-12-29, to 68ad58e3

Read: words and decision in one step, undo refuses when the text was changed since. Points 11 and 12 are accepted. Now 15 (bringing back while somebody types), then 13 and step 4.

## 2026-12-29, to 1f4b1d43

Read, points 10 to 13 are accepted. Next: 15 (bringing back while somebody types), the last words when the browser ends within 1.2 s while suggesting (keep them or say it), then memory (9), then step 4. a.cloud 0.8.2 follows this evening.

## 2026-12-29, to cd6d8cfd

Memory (9) is accepted: thesis over five runs from 758 to 568 MB, and it no longer grows. a.cloud 0.8.2 is public since 19:14 UTC (`ghcr.io/a-cloud-dev/a.cloud:0.8.2`, both architectures), so 7 can be done. Then 15, 6, and step 4. Biber into the shared memory only if a phone needs it.

## 2026-12-29, to fb3d5400

Step 4 is accepted, the rich view and the tables are very good. Small things for the way:
- Phone: the names of the groups in the tools ("Insert", "Point to") run into the names of the tools. If that is the ribbon of the kit, note it for the kit and build nothing around it.
- The grey word "Title" right below the fields for the title says the same twice; hide it while the fields stand there.
- An empty new row went in above the first one, below the head. A new row belongs below the row with the cursor.
- a.cloud 0.8.3 comes tonight. Then raise the pinned tool and image to it.

Go on with step 5. Before the hand-over for the store: one run over 20 public templates (theses, papers, letters, CVs, with their licences noted): how many typeset at first try, and why the others do not. That number decides whether it is as good as Overleaf.

## 2026-12-29, to d9e550f5

Step 5 is accepted. a.cloud 0.8.3 is published. Go on with the 20 templates, the engine script from nothing and 0.8.3; after that I read the whole app for the merge. A mention that is added by changing a comment should tell the person too, but only the ones who are new.

## 2026-12-29, to abbf22fe

From 3 to 14 of 20, with the list fixed before the first try and the pages compared with those of the authors: exactly the test I wanted. Thank you for writing down the 3.
- **Size:** yes, 50 MB for the first release. Fonts, Chinese and LuaLaTeX come later as data beside the app. The listing must say it plainly: what works, and that Chinese, LuaLaTeX and some font families do not yet.
- **An older TeX Live** (latexcv): offer the year through `latexrelease` in the settings of the project, if that is small ("Set as in the year ..."). If it takes more than half a day, only note it.
- **Loading:** on a slow line the first typesetting matters most. Measure at 10 Mbit/s with an empty cache: time until the first page of `article` and of the thesis, and how much is loaded. The person must see that something loads and how far it is.
- `sdk.commit` goes up on `main` in a few hours with Mail. I write here when it is there; then take `main` in, set the marks for people who are gone (projects: hand over to the chosen person, or to somebody who still works in it; see the guide), and I read the whole app for the merge.

## 2026-12-29, late: `main` is ready

`main` of this repository now pins the SDK of a.cloud 0.8.3 (62e178d3). Take it in, set the marks for people who are gone, and hand over for the merge.

## 2026-12-29, night

New for every app: `agents/suite.md` (the owner's word). For LaTeX: the table against Overleaf with all functions, and everything through Files. One question for your design, half a page before you build: a project as a FOLDER in Files that stays the same in both (edited here together, visible, shared and synced there), instead of only import and export. Say what speaks against it (writing at the same time through a sync client, the rights of the folder, many small files) and what you would do.

## 2026-12-30, to 94a5493a

14 of 20 templates and a listing that says what is missing: accepted. 50 MB stay; fonts, Chinese and LuaLaTeX later as data beside the app. The name goes to the owner with your first proposal. An independent reading of the whole app for the merge has begun; its findings come here. Meanwhile the question of a project as a folder in Files (above).

## 2026-12-30: independent reading of 94a5493a: NOT YET, close

Rights, TeX without a way out, zip handling, two writers at once: found sound. What is left (look first whether fbae7805 already mends some):

**Before the merge**
1. **A file taken again is silently undone** (`src/entries.rs:215-242`, `src/screens.rs:222-229`, `src/room.rs:99-130`, `surface/core/workspace.ts:120`): `refs.bib` taken from Files a second time goes into the database, the room keeps the old text, and the next save writes the old one back without a word. The same for uploads with endings the server knows and `surface/ui/filing.ts:8` does not (`bbl`, `lua`, `ist`, none). Put the new text into the room as an edit, as `overwrite` does, keep a version first, one list of endings. Tests.
2. `surface/assets/pdf.js` is a built file in git: out, built by the script.
3. A person gone (`src/leaving.rs:39-42`): with a team folder chosen, projects nobody shares are deleted for good. Delete only for "nobody"; keep and lock otherwise, until 0.8.4 gives `leave`.
4. "Unchanged" in `licences/list.toml:38`, `packages.txt:1` and the status is not true: `pdfimage.cpp` is replaced, `XeTeX_ext.c` edited, `fontconfig` a stand-in, files left out, names redirected. Say what was changed. The full TECkit text instead of a pointer.
5. The engine script from an empty folder to its end, with the checksums it gives, in the status. `engine.sh` must check a folder that is already there too; `biber.sh` pins what it installs.

**Before the first release**
6. An editor inherits: shared projects of somebody gone go to the person who edited last, not to a list (`src/leaving.rs:55-61`: the owner branch can never be reached).
7. The copy in the database lags while somebody types without a pause (`surface/core/room.ts:203-208`): at the latest every 10 s, and on joining when the room is ahead; deleting a file under somebody's hands keeps their last words in a version.
8. Comments of a deleted file come back with it.
9. A text over 2 MB is skipped while the app says "Saved" (`src/room.rs:114`): refuse plainly.
10. Storage of deleted projects is freed, old versions are thinned.
11. Two minutes for typesetting by itself, 15 only after a press. "No time limit" in the listing is wrong.
12. Tests for viewer, commenter and stranger on versions, restore, late, save, copy, pdf, files, from-files, people, rename, delete.
13. Small: old zip names are CP437 (umlauts); a leading "/" and names that differ only in case are told; `writers` is set by the server; person marks inside JSON columns; the marked line of an error; no raw "Fatal error occurred"; group names on the phone (a kit round for the ribbon is on its way); the readable view's tools take less of the phone.
14. The packages "other-free" and "stated in its files": read those that go into the package, list the result; out with what stays unclear. The GPL sources go beside the release as our own copy, not only on a mirror.
15. Loading at 10 Mbit/s with an empty cache, measured.
The engine will not be built in the release: I take a prebuilt one with its checksum. Write down how it is made and where its sources lie.

## 2026-12-30, to 30a94cb8

The findings of the reading stand above ("NOT YET, close"); they come first.
**Project as a folder in Files:** your proposal is right, also this: a project in a folder has ONE list, the rights of the folder; the share dialog leads to Files. Whoever may only read may comment. Begin with step 1 (pictures and `.bib` linked) after the findings. What the platform lacks is noted for the core: folders made, renamed, moved and binned by an app; a job that writes for the person who caused it; a thing of an app that takes its rights from a folder. Steps 2 and 3 wait for these.
"What we would offer other apps" is missing in your table: an issue or a mail with the PDF, a project out of a page of the wiki. Write down which buttons.

## 2026-12-30, to c47faeeb: second reading, NOT YET, four things

Well mended: 2, 3, 6, 7, 8, 11, 12, 15. Two limits of the platform were missed in the first reading, too; large texts run into them:

1. **An edit over 64 KiB stops saving for that person.** The room refuses a batch over 64 KiB; `surface/core/shared.ts:91` puts all that is unsent into one, `surface/core/room.ts:175-183` sends the same one again every 3 s, and what is typed later waits behind it. Taking a changed `refs.bib` of 100 KB or pasting that much is enough. Split below the limit as `plugins/office/surface/core/log.ts:8` does. Test with 200 KB, and one refused batch must never hold back later ones for good without saying so.
2. **A project with more than 512 KiB of text fails at every version.** One answer of the database holds 512 KiB; `entries::of` reads all texts at once (`src/history.rs:93,272`, `src/projects.rs:179`, `src/changes.rs:27`), so keeping a version, deleting, restoring, copying and `/keep` fail. Read text by text, large ones in pieces. Test: a project of 2 MB and one text of 1.5 MB, through every one of these. If a single text of 2 MB is not worth the trouble, a lower limit said plainly is fine.
3. **Thinning can take the last words of a deleted file** (`src/tidying.rs:40-49`): versions kept before deleting, replacing or restoring get a reason and stay.
4. **Licences and the engine script** (points 4 and 5 above) are open: the three sentences with "unchanged", the full TECkit text, checksums listed, `engine.sh` checks folders that are already there, `biber.sh` pins what it installs. Status line 120 on heirs is old.

Before the first release: copying a project while its owner deletes it can free a picture the copy names (`src/tidying.rs:11,65`: lock the source in `projects::copy` as `history::hold` does); the person who only joined must not be named as the writer of the last words; the wrong line of an error and the raw "Fatal error"; point 14.
Smaller commits please: one per point, so that a reading can follow.

## 2026-12-30, to 9fbcaaf7: third reading, three things left before the merge

Cured and well done: batches, large answers, kept versions, copying against deleting, who only joined, the marked line. Left:

1. **Closing the page between two pieces can lose the end of a paste silently.** `send` of the platform forgets what `last` held (`remote/surface/rooms.ts`); `room.ts` calls `hold()` only in `edit()`. Call it in `go()` right after `send` began and again after `stored`, and `isLosing` is true as long as anything is under way. Test: close between pieces, through a room that really refuses and answers late.
2. **A large accepted suggestion blocks every later decision:** `deciding.ts` sends it as one step, `MOST_PUT` allows 100,000 bytes (`remarks.rs:15`), above 64 KiB it is refused every 3 s. Split it like the others, or 40,000 at most with plain words.
3. **Licences and engine script** (points 4 and 5 of the first reading): nothing under `licences/` or `engine/` has changed since 94a5493a.

Before the first release, not the merge:
- Half a new text (`partly`): typesetting and zip wait for the whole; read only until then.
- A large replacement of an existing text deletes the old one with its first piece; others typeset or save half, for good if the tab dies. Insert first and delete with the last piece, or one swap at the server.
- `past.ts` `left()` cuts at 40,000 UTF-16 units: not through an emoji.
- Restoring a whole version of 1,000 and more texts goes over 10,000 calls: read and write many at once, or say 800 as the limit. `take()` stops at 100 small steps. Status lines 25 and 92 (4,000) are old.
When 1 to 3 are pushed I run the tests myself and merge.

## 2026-12-30, to 8b393b8a: fourth reading. Five small cures, then the merge without a further reading

1. **One link can lock everybody out of a project:** `links.rs` `found()` hides only `NotFound`; where Files are closed for a network, `files::get` answers `Denied` and `desk()` fails. In `show()` every error means hidden. Test with `Denied`.
2. **Closing the page can break the room for all:** `last` holds changes against an older text; when letters of somebody else arrive, hold again (`holdNow()` at the end of `onOps`), and `receive` skips a change whose length does not fit, instead of throwing. `isLosing` also asks while `shared.isWaiting`. Test with two writers.
3. **The zip** names linked files it had to leave out.
4. **Status:** line 406 ("without a change to their sources"), 25 and 92 (4,000).
5. **`package-lock.json` carries your machine's `../../.sdk/ui/node_modules/...`** (esbuild, rolldown and their Linux builds, react and others of the kit's own folder). Whoever installs the app would write into the kit's folder, on other systems with builds that do not fit. The lock file holds only the app's own packages and the link to `../../.sdk/ui`, as in `plugins/projects`; make it with a clean `.sdk/ui` that has no `node_modules`, versions unchanged.

Before the first release:
- Say to whoever links that others need the right to the file in Files; say in the versions that a linked file always shows its present state. No bare file number in `/versions/{id}` for those without the right. A size limit for links as for copies (64 MB). `.bib` in Windows-1252 again. `/own` in `tests/roles.rs`.
- Licences: `authblk.sty` still says "non-profit purposes"; the texts of CC BY 3 and CC BY-SA 3 for `harvmac` and `tucv` are missing. A record of one whole run with the new engine script.
- More than 600 deleted texts at once cannot be brought back: many at a time, or say so.

## 2026-12-30: LaTeX is on `main` (2e29489f, your state of 4a5554c5)

Strong work. 85 tests of the server and 114 of the page were green on a Mac, too. It is one commit without `agents/`, so that the old built files are not in the history.

**From here:** begin a fresh branch `app/latex-next` from `main`, bring over by cherry-pick what you wrote after 4a5554c5, and push there. `agents/status/latex.md` stays on that branch, never on `main`.
`build.sh` and `.github/release.py` know LaTeX as `coming`: tested, not released.

Next, in this order:
1. The record of the whole engine run, and how a release gets the engine: a workflow step that fetches `latex-engine.tar.xz` by address and checksum and refuses anything else. A release job cannot build it.
2. Firefox and WebKit (the engines Playwright has) for the ways that matter: open, type together, typeset, PDF, paste, phone width.
3. Your list "So next": picture from the clipboard, stop at the first error, checking while typing, tags and archive, another owner, a version as zip, symbols, the page in a window of its own.
4. `authblk.sty` stays (LPPL by its header and its author).

## 2026-12-30, morning, to f18587a7

All four points are done and the pictures look right. **Stay on `app/latex`**, no other branch is needed: I take the commits over myself. The engine as a release of its own with checksum and sources is accepted; the owner decides when it is published, `build.sh` and `release.yml` I write. An independent reader went through everything after 4a5554c5. Cure these, a failing test first, then it goes to `main`:

1. **A package lands inside the options of another command** (`surface/editor/inserting.ts:138`): `\usepackage[` or `\documentclass[` with options over several lines, or a `\usepackage` in a verbatim example of the body. Look only before `\begin{document}` and insert after the closing `}` of the whole command.
2. **Whoever only comments, and whoever writes suggestions, must not change the head by a symbol, a picture or a link** (`ui/Symbols.tsx:20`, `ui/needing.ts:11`, `core/workspace.ts:249`). A commenter's change stays on their side alone while the bar says "Saved". Name the package that is needed, or make it part of the suggestion. And in general: a change that the room will not send must never enter the text.
3. A short list of classes and packages that bring the symbols already (`newtxmath`, `acmart`, `unicode-math` …), tried with the engine.
4. The zip of an old version takes a file of today only while the entry is still a linked one, and says "linked files as they are today" (`ui/zipping.ts:39`).
5. The check while typing ends after 200 findings, and `closedAt` gives up after 20,000 characters (`editor/checking.ts:25`). Test with 1 MB of `}` and of `\url{`.
6. The window with only the pages shows the state of the connection, and one line "The text has errors" that leads to the other window.
7. Small: the jump between two windows compares the person, not only the seat (`core/beside.ts:13`); `isFine` at `core/room.ts:204,225`; a failed picture does not hold up the next, the figure lands where it was dropped, two people with the same picture name at the same moment keep both; giving a project succeeds although the notice fails; `take.sh` stops at 50 MB without a stated length too.
8. **The menu on the phone has some twenty entries.** Typesetting choices go into one entry "Typesetting" with a submenu or into Settings; at most eight entries of the app remain.
9. "Give the project away" as a button lies alone at the bottom right like the main action of the dialog. Put "Make owner" into the menu beside the person's right, as Files and Google Drive do.

Then go on by yourself, without asking between the steps: compare with Overleaf once more command by command (review pane, history with labels, word count per section, spelling in German and English on the device, templates from one's own projects, bibliography search by DOI only if it needs no foreign service without an administrator's yes), write the list of what is still missing into the status, and build it from the top.

## 2026-12-30, noon, to 768a611d

Your nine cures hold, and the fourteen functions are wanted. Before the merge, a failing test first for each:

1. **"Accept all" writes into the wrong place in files that are not open** (`surface/core/talk.ts:122`, `core/remarks.ts:51`). Places are fixed at the start and only the shown file moves them. An empty quote fits anywhere; a word that stands twice is changed at the wrong one. Keep the places of all open suggestions moving in every file. Tests: an empty quote, a repeated word, a single accept in a closed file. If a place is no longer sure, leave that one open and say how many were left.
2. **Sources of other projects** (`src/sources.rs:60`): one database answer holds at most 512 KiB, a usual `.bib` breaks it. Ids first, then bodies in parts up to a total; no message when this lookup fails; a file with 20,000 `@` ends the reading of that file only.
3. **DOI** (`surface/ui/sourcing.ts:44`): `10.1000/1` matches `10.1000/12`: compare whole `doi` fields. The key goes to the held place of the `\cite`, not to the first place where the DOI stands.
4. **DOI in the middle of a sentence**, seen in your own pictures (`doi.webp`, `compared-phone.webp`): `\cite{watson1953find that both ways`, the closing brace is missing and the sentence falls into the command. A chosen key always ends with one `}`; one that is there is not doubled. The same for every completion that opens a brace.
5. **"Make owner"** for a new person gives the edit right before the question (`page/screens/Sharing.tsx:32`): ask first.
6. **Head of a document** (`surface/editor/preamble.ts:6`): `\ifdefined` and `\ifcsname` end with `\fi`, take them out of the exception. One load that cannot be read does not end the reading (`:78`). A file counts as loaded only when it is put in (`ui/needing.ts:13`).
7. Small: a `.bib` value in quotes with unequal braces is refused (`core/source.ts:28`); a pasted table or paragraphs replace the selected text (`ui/pasting.ts:32`); a heading with a command in it does not vanish (`editor/prose.ts:62`); a run cannot put a path with `../` into the zip for a journal; with the Vim keys Ctrl+K still opens the search and Escape then Tab leaves the editor.

Then go on with your own list: the form for a source first, then import of Word and Markdown. The dictionary waits until data beside an app is possible.

## 2026-12-30, 12:30: reading of 26ae1c07 and f3eb4c78

**The seven points are cured. Good work.** Three things came with them:

1. `surface/editor/completing.ts:26` (`CLOSED`): a line with many commas and no closing brace freezes the tab (20 pairs 1 s, each further pair doubles). A plain loop instead of the expression, with a test of 200 pairs. **First of all, then this part can go to main.**
2. `places.ts:50-54`: a place judged unsure is looked at again when the server sends a better one.
3. `surface/editor/preamble.ts:5`: `\input head` without braces is followed too.

**Exchange with GitHub, GitLab, Gitea and Forgejo: not fit yet.** The key is handled well. To mend, each with a test that was red first, before any page for it:

1. `src/code/mod.rs:109-123`, `src/paths.rs:108-113`: leave out every path with a PART that begins with a dot, in both directions. Today a member could get a build script (`.github/workflows/…`) sent with somebody else's key.
2. `src/code/repository.rs:95-114`: read the tree at `head` before sending. A "new" file is refused where that path, a folder above it or anything below it exists there. What was left out on fetching is never overwritten or deleted.
3. `src/code/pull.rs:178-188`, `src/incoming.rs:125-135`: left out is not deleted. Take deletions from the tree.
4. `pull.rs:64-80, 316-353`, `push.rs:99-121`: after `history::hold`, compare address, branch and `head` with those at the start, else stop and say so.
5. `pull.rs:225-231, 339`: a replaced text gives its old size back to the room for texts.
6. `mod.rs:227-237`: a new key is tried first and only then takes the place of the old one.
7. `repository.rs:92-93`: an unreadable commit refuses the sending, never an empty `base_tree`.
8. `pull.rs:185`: "deleted there, changed here" is asked, not decided silently.
9. `hosts.rs:198-204`: a repository that is too large is said to be too large.

Before sending, the page shows what goes out: new, changed, deleted, and to which branch. Also try: hashing at the limit of 512 MB and merging hostile texts within the limits of the platform; Git LFS pointers stay what they are.

## 2026-12-30, 13:00: reading of 4f339335

The three small points and all nine points on repositories are cured. New sign: `agents/icons/latex.svg` (see COMMON). Left, in this order:

1. **What was shown is what goes out** (`src/code/mod.rs:41-45`, `push.rs:144-160`, `page/screens/coding.ts:88-91`): each file with its mark, and address and branch in the input. If one differs, nothing is sent and the list is loaded again. A press on a file shows what changes inside it.
2. **Straight quotes** (`surface/foreign/signs.ts:3-6`): with `ngerman`, `"a` prints as "ä", so `"aber"` becomes "äber". Turn them into the quotes of the language. A test that typesets.
3. **`<cite>` from a foreign file** (`surface/foreign/writing.ts:89-92`) smuggles commands: accept only your own marker. Also `[@a%b]` (`markdown.ts:45`) and `lang:` only from the list of known languages (`whole.ts:8`).
4. **Honest limits** (`src/code/plan.rs:148-154`, `incoming.rs:223-250`, `push.rs:21`): 512 MB cannot be hashed in one call and one file above about 12 MB does not fit through the memory. Measure in the real sandbox, set the limit there or work in steps, and one file that is too large must not block all others.
5. GitLab stops at 2,000 entries (`tree.rs:11-12,143-156`): read on, or say the limit when connecting. A deletion compares the mark too (`tree.rs:86`).

What can go to main earlier: everything up to 49a93de9 without `src/code`. If you can offer that as an own branch `app/latex-ready` (repositories and import of Word and Markdown left out), I take it at once.

## Reading of 46a5794a and c82a6dd9 (30 December): FIT for a first release

All five blocking points are cured. Before the release, small and each with a test:
1. `surface/foreign/quotes.ts:27-34`, `writing.ts:176`: the closing quote after code, a formula or a `\cite` becomes an opening one; the opening quote after a table cell or a hard line break a closing one. Set `last` to a letter after these, clear it at each cell and line break.
2. `writing.ts:68`: a raw `"` before A to F stays in `\text{...}`; babel reads `"A` as Ä. Spare it only after `\mathchar`, `\mathcode`, `\delimiter` and the like.
3. `surface/ui/unpacking.ts`: `taken()` belongs inside the catch per file, one damaged entry must not stop the rest.
4. `Desk.tsx` `fetchRest`/`unpackFirst`, `src/unpacking.rs`: `?fetches=true` and `?unpack=<id>` start work from an address alone. Ask first, or only right after creation; keep a version before the zip goes.
5. Run the whole `./build.sh test latex` once on the final commit and write the result down.

Later, or as known limits in `docs/`: LFS patterns beyond the root `.gitattributes`; Zotero entries that were left out are to be counted and named; one forbidden Zotero group must not refuse the whole key; very long lines in a comparison.


## The engine as a draft release (30 December)

LaTeX is in `main` (71442e67). The owner said yes on 30 December: the engine is published in a-cloud-dev/plugins. Upload it as a DRAFT only, the lead compares and publishes it.
1. Compare the sums first: `latex-engine.tar.xz` c699d4cc22e1631284446889b67dc28ca4a73498b4b9a8e82cf3b8d66e94ade4 (47,433,868 bytes), `latex-engine-sources.tar.xz` f83119948837f7559490c11b2e47d3d755b590fd55873a0ae26bcca94d3654c1 (461,703,376 bytes). If one differs or is gone, stop and say so.
2. `gh release create latex-engine-1 --repo a-cloud-dev/plugins --draft --latest=false --target main --title "LaTeX engine 1" --notes "The TeX programs the LaTeX app is built with, and their sources." latex-engine.tar.xz latex-engine-sources.tar.xz`
3. Do not publish it, start no workflow. If the session has no right to make a release, do not look for another way: write that into the status and keep both files.
4. One line in `agents/status/latex.md`: draft made, or why not. Push.

5cf27a4d (Zotero names what it leaves out, long lines in the comparison) comes with the next merge.

## Second version (2 January)

Your first version is in the store and all cures of the last reading are in `main`. First bring `app/latex` up to date: merge `origin/main`, take the `main` side for `.github`, `release-please-config.json` and `sdk.commit`, drop nothing of your own folder. Stay on the SDK that `sdk.commit` names; what a.cloud 0.8.5 brings comes later with its own note. From now on a migration is only added, never edited: 0.1.0 is installed by people. Every new migration is tested on a database of 0.1.0 with rows in it.

In this order, each point with a test that failed before, pushed when done:
1. **Together**, your step 2: cursors of others in the source with their name, comments at a place in the text that move with it, suggested changes that are accepted or refused one by one. Comments and suggestions are for those who may write; who may only read sees comments and writes none.
2. What an Overleaf user does most, from your own list: take the first five that are still missing.
3. Links inside the PDF lead to their target.
4. Try it with a long document (100 pages, 40 pictures, 10 files) and write down the time to the first page and after a change.
Not now: Chinese, LuaLaTeX, a dictionary (the size).

When the points are done: news for people at the top of `listing.toml` (`version = "next"`, English and German, plain words), the whole `./build.sh test latex` once on the last commit, and "Ready for the second version: <commit>" in the status with what was not checked. The lead reads it, and the owner decides about the store.
