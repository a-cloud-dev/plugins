# LaTeX: status

Branch `app/latex`, folder `plugins/latex`. Written 2026-12-29, last changed 2026-12-30. **On `main` since 2e29489f.** What came after stands in the first section below. Newest section first.

## a.cloud 0.8.4 and the engine, 2026-12-30, evening

- **The draft release of the engine is not made: this session has no right to it.** The owner said yes to me directly. Both sums were compared again and are the ones you name. The `gh release create` you gave was refused at the first step: "HTTP 403: Creating, editing, or deleting releases is not permitted for this session type." Nothing was uploaded, no draft and no tag exist, and I looked for no other way. Both files are kept in `/opt/tl/kept/new` of this container, which does not last for ever. `engine/engine.sh` makes them again with the same sums.
- **SDK 421c95cb:** the app builds and its tests pass with it: `./build.sh test latex` with `sdk.commit` raised in a tree of its own, exit 0, 261 tests of the web part and 155 of the Rust part. One line in a test was missing; it now fits the old and the new SDK. `sdk.commit` stands for all apps and lies outside my folder, so I have not changed it. Not tried in a running a.cloud 0.8.4.
- **`surface/assets/word.js` is no longer in git.** It is built, as `tex.js` and `pdf.js` are, and the one in git was older than its source. `engine/take.sh` ends with `bundle.sh`, which makes it anew, so a package made with `build.sh` was never wrong. The packages I measured by hand today held the old one; made anew it has 49,981,918 bytes.

## After 71442e67, 2026-12-30

The app is on `main` with what stood at 06f3d021. **New since then, one commit: d1d38039.** It can wait for the next release.

- **Zotero says what it gives no source for**, such as a loose note or a file without details: how many, and the names of the first five. Only the person who fetches sees the names; nothing of it is kept.
- **A long line in a comparison** begins shortly before the change. Before, a change after the first 9,000 characters was not seen.
- **Git LFS below the top folder:** no change. A file kept in LFS is known by its content when it is fetched, wherever its pattern stands. Only a new file from here that a deeper `.gitattributes` would put into LFS goes there as a usual file. This stands in `docs/limits.md`.
- **Room in the package:** 49,981,781 bytes, 18 KB below 50 MB. Packing the TeX files at level 22 in place of 19 gains 2 KB on 5 MB, so I left it.

**`./build.sh test latex`** with d1d38039 on `main` (71442e67): exit 0, 261 tests of the web part, none skipped, 155 of the Rust part, "Everything fits." I put the engine there by hand, as no address for `LATEX_ENGINE_FROM` is known to me: packed again, my files give the sum in `engine/release.txt`. After it only `docs/limits.md` changed, and `main` is merged into this branch.

`release-please-config.json` on `main` has no entry for `latex`; it stands on this branch.

**Checked** besides: the new question to Zotero against a public group on api.zotero.org, by hand; the message at 390 px, dark and German, with a made-up answer. **Not checked:** a real key of Zotero.

## Your reading of c82a6dd9 is done, 2026-12-30

**Taken into `main` as 71442e67.** It was 06f3d021. Each point with a test that was red first.

1. **Quotes** after code, a formula and a `\cite` close; at the start of a cell and after a line break they open.
2. **A raw `"` in a formula** goes, also before A to F. It stays only where TeX reads a number: after `\mathchar`, `\delimiter`, `\mathcode`, `\mathchardef` and the like.
3. **One damaged file in a zip** is named, the others come.
4. **An address alone starts nothing.** `?fetches=true` and `?unpack=<id>` count only for the person who made the project, in its first ten minutes. Later there are "Unpack here" and "Fetch changes". A version is kept before the zip goes.
5. **`./build.sh test latex` on 06f3d021: exit 0.** Run on `main` (de431b35) with this folder and `latex` added to the list in `build.sh`. 260 tests of the web part, one skipped as it needs the engine (it passes in my folder); 153 of the Rust part; "Everything fits." Package: 49,986,435 bytes, so 13.5 KB are left below 50 MB.

From "later": a Zotero group the key may not read is left out and the rest is shown. The other three stand in `docs/limits.md`.

**Sending, tried against a real server.** Gitea 1.25.2 with its own certificate, entered as a server in the network of the administrator, used through the page in the real a.cloud: connecting with a key; the first fetch; sending three files, one of 5 MB with an umlaut in its name, all with the right mark there; a changed and a deleted file; "somebody sent something there meanwhile", with nothing sent; a conflict, both kept and sent. No fault found. I entered the server in the database, not on the page of the administrator.

## Ready for a first release, 2026-12-30

**Take the head of `app/latex` as a whole.** Your five points of 13:00 are cured, so nothing has to be left out and there is no branch `app/latex-ready`: the owner said on 30 December that it is not needed.

- **In:** everything in "Compared with Overleaf" below, and since then: the form for a source, signs for each kind of file, import of Word and Markdown, repositories, Zotero, large zips unpacked in the browser, the new sign.
- **Not in:** see `plugins/latex/docs/limits.md`.
- **Needs** a.cloud 0.8.3. **Package:** 49,977,932 bytes. To stay below 50 MB the pictures are 1280 x 800 and `strip` is `true`: a crash in the log no longer shows names of functions.
- **Off until an administrator switches it on:** DOI, repositories, Zotero.

### Your five points of 13:00

1. **What was shown is what goes out** (58000b8b). Each file goes with its mark, and address and branch go with it. If one differs, nothing is sent, the list is loaded again and the page says why. A press on a file shows what changes inside it, or that it is no text.
2. **Straight quotes** (cf9f7223) become the quotes of the language; a test typesets it with the real engine.
3. **Foreign files** (cf9f7223): only our own marker makes a `\cite`, keys and `lang:` are checked.
4. **Honest limits** (479671dd, 2ffba76f, afdaed6d), measured in the real a.cloud, numbers below. Fetching comes in steps, by itself; one file that is too large is named and the rest comes. When a repository is too large to come packed, it comes file by file.
5. **The end of the list** (2ffba76f): more than 2,000 entries at GitLab, or a list GitHub cuts, is said when connecting. A deletion compares the mark too.

**A fault my tests did not show:** one call from an app to a.cloud takes about 1.25 MB (the guide says 1 MiB). A file above 0.93 MB, as base64 in the body of a request, always failed in the real sandbox and never with the stand-ins. The body is now written in pieces and sent as a blob. A test guards the size of each body.

| Measured in the real a.cloud | |
| --- | --- |
| largest body of a request handed over at once | between 0.93 and 0.97 MB of file as base64 |
| one file for GitHub, in pieces | 16.8 MB passes, my limit is 10 MB |
| one file for GitLab or Gitea, with its mark | 8.8 MB passes, my limit is 6 MB |

The request to the server itself was refused in this measurement; what is measured is the work of the app before it.

![A conflict, on the desk and on the phone](latex/git-conflict.webp)
![What changes inside a file](latex/git-inside.webp)

### Zotero

A person enters an own key; it is tried first and kept only if Zotero takes it. Then a list, their own or of a group, becomes `zotero.bib`, and "Fetch again" brings it up to date. In an open text it arrives like typing, so it can be undone. The project remembers the name of the list for everybody who may write; the key stays with its owner. Up to 1,500 sources.

![Zotero, on the desk with a made-up list, on the phone with a wrong key](latex/zotero.webp)
![The form for a source, the import of Word, the signs of the files](latex/source-word-icons.webp)

### A reader asks for the right to write

"Ask to write here" in the menu of whoever may only read or comment. The owner is told, once a day for each person and project, and the message leads to the window for sharing. Tested in `elsewhere.rs` and `roles.rs`, and in the browser with two people.

![The menu, the answer, and the message for the owner](latex/wish.webp)

### Checked

- After the request for writing rights was added: 258 tests of the web part and 151 of the Rust part, clippy and `check`, all green, in my folder. The whole `./build.sh test latex` ran before it:
- `./build.sh test latex` on a6bfa969: exit 0, 256 tests of the web part (one skipped there, as it needs the engine; it passes in my folder) and 150 of the Rust part. After it, besides that request, only licences, pictures and `strip` changed.
- In the browser against the real gitlab.com with a public repository: fetching, a conflict, "keep both", a file deleted there, what changes inside a file. At 1440 light and English, at 390 dark and German.
- Zotero: a wrong key against the real server. The picture of the lists uses an answer I made up.

### Not checked

- **Sending** to a real GitHub or GitLab, and fetching from a real GitHub: I have no account there. Tests with stand-ins only. Gitea was tried later, see the top. Forgejo itself was not.
- A real key of Zotero, and so a real list through the app. The form of the answers I took from a public group.
- Files written by Microsoft Word itself, Safari, a real phone, a screen reader.
- One message stays in the console: 409 for `live/project/…/snapshot`, when two pages save the same state. It comes from the live part of the kit, see below.

### Next

A dictionary, LuaLaTeX and Chinese once data beside an app is possible.

## To decide by the lead

1. **Size** is decided: 50 MB for the first release. The package has 49.98 MB. Chinese, LuaLaTeX and more font families come later as data beside the app.
2. **Name.** My proposal is the first.
   - **LaTeX**: says what it is, like "PDF" and "Wiki" in the suite.
   - **Typeset** / **Satz**
   - **Papers**
3. `pplib` is out, see the answers of the evening. Nothing to decide unless you accept what Debian says.
4. `.release-please-manifest.json` has no line for `latex`. It is outside what I may change.
5. **Where the engine lies for a release**, see the next section.

## Compared with Overleaf once more, 2026-12-30

Command by command, against its public pages. Done since your nine cures, one commit each:

1. **Words for each section**, the parts between `%TC:ignore` and `%TC:endignore` left out.
2. **Accept all, refuse all** above the suggestions, with undo. Cured on the way: accepting one could close it twice and show an error.
3. **History with only the named versions.**
4. **Templates from one's own projects.** The owner switches it on in Settings; the project then stands under "Begin with" for everybody who may open it, and pressing it makes a copy. Nobody gets to see more than before (tests in `roles.rs`, `shelf.rs`).
5. **A zip for a journal**, with the finished list of sources (`.bbl`), index and glossary. Only while the pages are fresh and without errors, else it says so.
6. **A source by its DOI.** Type or paste a DOI into `\cite{…}` and choose it: the entry goes to the end of the first `.bib`, tidied, and its key into the text. A DOI that is there already is not fetched again; while suggesting, both are suggestions. **It is off until an administrator switches it on** ("Sources by DOI"); without that, the server asks nobody. Then only the DOI goes out, from the server and not from the browser, to `doi.org`, `api.crossref.org` or `data.crosscite.org`. The administrator also sees these three hosts among the permissions of the app.
7. **Spelling in the source view** by the browser, only on the words of the text: no commands, names, formulas, code or comments. It is told the language of the document. A switch in Settings, kept on the device. No dictionary comes with the app, see below.
8. **A table from a spreadsheet or a web page** is pasted as LaTeX, columns of numbers on the right; inside a table only the rows. Words together with a table stay plain words.
9. **Presenting, and keys in the pages**. One page at a time over the whole screen: arrows, space, Page Up and Down, Home, End or a click turn it, Escape ends it. Where a browser gives no full screen, it fills the app's own area. In the pages view the arrows left and right go page by page, `+`, `-` and `0` change the size. Cured on the way: the mark for the cursor's line covered a whole slide.
10. **Sources from one's other projects.** From the third letter in `\cite{…}`, words of author, title or key also find sources in the `.bib` files of every other project one may open, with the project's name beside them. Choosing one copies its entry into this project. Whoever may not open a project learns nothing of it, not even that it exists; what lies in the trash is not searched (`tests/sources.rs`). Linked `.bib` files are not searched.
11. **The files of the last run**, one by one, beside "Raw log": `.aux`, `.bbl`, `.log` and so on, also after an error.
12. **Accept or refuse only what is selected.** With text marked, the two keys above the suggestions count and take only those in it.
13. **Vim keys**, a switch in Settings, kept on the device, not offered on the phone. The library is `@replit/codemirror-vim`, MIT.
14. **Words pasted into the rich view** keep headings, lists, bold, italic and links; `hyperref` is added when a link needs it. In the source view a paste stays plain, and so does everything with code or commands of LaTeX in it. Cured on the way: the rich view showed the address of a link instead of its words.

![Suggestions all at once, and words for each section](latex/review.webp)
![A project as a template](latex/template.webp)
![The switch of the administrator, and a DOI in the text](latex/doi.webp)
![A pasted table](latex/table-pasted.webp)
![Pasted words in the rich view](latex/words-pasted.webp)
![A presentation](latex/present.webp)
![A source from another project, on the phone too, and the files of a run](latex/elsewhere.webp)
![Only the suggestions in the selected text; the keys of Vim](latex/selected-vim.webp)
![Settings, a DOI and the words on the phone](latex/compared-phone.webp)

**Checked:** `./build.sh test latex` on `main` (b866e1c2) with all fourteen: exit 0, 190 tests of the web part and 95 of the Rust part. In the running app at 1440 px: all fourteen, the DOI against the real `doi.org`; the journal zip has `main.bbl`, text, sources and picture in it. At 390 px: the words, the template, the DOI and the switch for spelling, presenting, the sources of other projects and the files of a run, but not accepting all or a part, the named versions, the journal zip, the pasted table and pasted words. Cured there: the entries of the completion list were too low for a finger, they have 44 px now.

**Not checked:** which words a browser really marks as wrong; the browser here shows no marks to a script, I only saw that the right words are handed to it and the others not. Where it gets its dictionary, and whether a language is there, is up to the browser and the system: Chrome and Firefox may have to fetch one first, and Chrome has an "enhanced" check that sends words to Google if somebody turned it on. A real copy out of Excel, Google Sheets or LibreOffice; and out of Word or Google Docs: I pasted tables and words as such programs write them. The real upload page of a journal. In the running app not tried: a DOI while suggesting, "Refuse" for a part, and the files of a run that ended with an error.

What was still missing here is in now, or stands under "Next" at the top.

## Your nine cures of 2026-12-30, morning

I stay on `app/latex`. Each is in, with a test where one could be written.

1. **Packages.** `editor/preamble.ts` reads the head as commands, up to `\begin{document}`: options over several lines, comments, a date behind the name, `filecontents`, verbatim, `\if … \fi` and definitions. A package goes behind the last whole command. New by trying it with the engine: `amsmath` and `hyperref` go before `cleveref`, which refuses the other order.
2. **Rights.** Whoever suggests gets the package as a suggestion too, and is told in which file it stands. Also cured: "Replace all" while suggesting changed the text itself, now it suggests. In general, a change goes into the text only with the right to write, whatever asks for it (`tests/rights.test.ts` runs the whole workspace as reader, commenter and writer).
3. **Who brings the symbols**, each tried with the engine, 34 classes and 60 packages: `acmart`, `beamer`, `cas-sc`, `cas-dc`, `newtx`, `newtxmath`, `newpx`, `newpxmath`, `txfonts`, `unicode-math`, `fontsetup`. `amssymb` after `newtx`, `newpx`, `acmart` or `unicode-math` was an error, so it is no longer added. Known gap: `unicode-math` has no `\square` and `\lozenge`; the picker still offers them.
4. **Zip of an old version**: a file of today only while the entry is still a linked one, and it says "The zip has the linked files as they are today".
5. **The check** ends after 200 findings, a group after 20,000 signs. With a million signs of each of 24 kinds I found that the outline, the head of the document, the word count, the rich view and the macros hung as well. All cured: every kind is read to its end by all of them (`tests/million.test.ts`).
6. **The window with only the pages** says "Connected" or "No connection", and "The text has errors" at the foot; a press leads the other window to the first one. Tried with the network off and on again.
7. **Small ones.** The jump counts a window as yours only if the person is the same and nobody else sits on your seat. `isFine` stands at both places. Pictures get their name from the server under a lock (`/projects/{id}/pictures`), so two at the same moment both stay; a picture that fails holds up nobody; the figure lands where it was dropped, also when somebody writes above it meanwhile. Tried with two people dropping the same file at once. Giving a project no longer depends on the notice; **no test for that one**, I found no way to make a notice fail. `take.sh` stops at 50 MB without a stated length, tried with an endless answer.
8. **The menu.** On the phone seven entries of the app: undo, redo, share, suggestions, history, symbols, settings. Typesetting choices, the size of the letters and "Typeset from scratch" are in Settings. Saving the PDF and the own window stand above the pages, the search in all files and the word count above files and outline.
9. **"Make owner"** stands in the menu beside the person's right, and asks once. Nobody gets a right before the answer.

![Menu, settings, pages and files on the phone](latex/menu-phone.webp)
![Make owner beside the right, and the window with only the pages](latex/owner-window.webp)
![A symbol and its package as suggestions](latex/suggested.webp)

**Checked:** `./build.sh test latex` on `main` of then with this branch: exit 0. In the running app: all of the above with two people, 1440 and 390 px.

## After the merge: your four points of 2026-12-30

### 1. The engine

**Record of the whole run** 2026-12-30: clean clone of `8f799004`, empty folder, everything fetched again, one command, nobody touching it, exit 0.

| Step | From to (UTC) | |
| --- | --- | --- |
| Fetch and unpack the sources, checksums right | 01:59:01 to 02:07:01 | 8 min |
| Programs of TeX | 02:07:01 to 02:42:42 | 36 min |
| Biber and Perl | 02:42:42 to 02:54:20 | 12 min |
| Shelves and formats | 02:54:20 to 02:55:12 | 1 min |
| Pack both archives | 02:55:12 to 03:01:33 | 6 min |

Against the archive you have: the sources are the same to the byte. In the engine 5 of 207 files differed (`biber`, `perl`, both formats, and the index that holds their sums), and I looked why: only the time of making stood in them, one byte in each format, a few lines in Perl's settings, "Compiled at" in Biber. The scripts now give the programs the day of TeX Live 2026 instead. **So the archive is a new one:**

| File | Size | SHA-256 |
| --- | --- | --- |
| `latex-engine.tar.xz` | 47,433,868 | `c699d4cc22e1631284446889b67dc28ca4a73498b4b9a8e82cf3b8d66e94ade4` |
| `latex-engine-sources.tar.xz` | 461,703,376 | `f83119948837f7559490c11b2e47d3d755b590fd55873a0ae26bcca94d3654c1` |

Biber, the shelves and the packing were made anew for it, the programs of TeX are those of the whole run. **A second round of those steps, half an hour later, gave both archives again to the byte.** On this machine only; another one was not tried. My four documents give the same words as before with pdfLaTeX and XeLaTeX, and three projects, one of 118 pages, are set in the app with it.

**How a release gets it.** `engine/take.sh`, new, with the checksum in `engine/release.txt`:

- It fetches from the address in `LATEX_ENGINE_FROM`, only over https, at most 50 MB, and compares the checksum before it unpacks anything. Another file, a missing one, a larger one or plain http ends the build with a sentence. Tried with each of these against a small server of my own.
- If the right engine lies there already, each file is compared and nothing is fetched. At the end it makes our own scripts (`engine/bundle.sh`).

What it needs from you, as both files are outside my folder. In `build.sh`:

```
engine_of_app() {
  if [ "$app" = office ]; then "$root/kit/office/engine.sh"; fi
  if [ "$app" = latex ]; then "$root/plugins/latex/engine/take.sh"; fi
}
```

In `release.yml`, step "Build the package", under `env`:

```
LATEX_ENGINE_FROM: https://github.com/a-cloud-dev/plugins/releases/download/latex-engine-1/latex-engine.tar.xz
```

The address is my proposal: a release of its own with both archives, the engine and its sources (462 MB, because of the GPL). **You have to put them there**; I make no releases.

### 2. Firefox and WebKit

Firefox 162.0.2 from Mozilla, and WebKitGTK 2.52.6 with its own small browser, as Playwright's builds of both are not on this machine. **WebKitGTK is not Safari.**

| Way | Firefox | WebKitGTK |
| --- | --- | --- |
| Open, typeset with sources, page drawn | yes, first page after 5.6 s | yes, first page after 6.0 to 10.4 s |
| Type together with somebody in Chromium, `ä ß` too, both directions | yes | yes |
| Undo only one's own | yes | yes |
| Double-click on the page finds the line | yes | yes |
| Rich view, typing in it | yes | shown; typing not tried |
| PDF downloaded | yes, 206 kB, a right PDF | not tried |
| Picture from the real clipboard | yes, and in Chromium too | **no:** the browser tells the page of an empty clipboard. Nothing to be done in the app; uploading remains. Pasting words works |
| Phone width | yes, 390 px, nothing wider than the screen | yes, at 447 px, the narrowest its window goes |

The times are from a machine that was making the engine at the same moment, so they say little. No fault of the app was found that only one browser has.

![Firefox](latex/firefox.webp)
![WebKitGTK](latex/webkit-now.webp)

### 3. "So next": all eight are in

| Point | How it is now |
| --- | --- |
| Picture from the clipboard | yes | |
| Stop at the first error | yes | |
| Checking while typing | braces, dollars, begin and end, unknown references and sources. On 260 files of the 20 templates it says 2 things: one is a source that is really missing, the other a label made by the class, which it now leaves alone |
| Tags and archive | each person's own, others do not see them. In the side bar, with Undo |
| Another owner | in "Share", only to somebody who may write already. That person is told, the giver may go on writing |
| A version as zip | yes | |
| Symbols | 171, searched by name. Outside a formula the dollars come with it, and the package it needs goes into the head |
| Page in a window of its own | menu, "Pages in their own window": a link to open or copy. It typesets by itself; a double-click shows the line in one's other window, and the other way round |

![Tags](latex/tags.webp)
![Another owner](latex/owner.webp)
![Pages alone, wide and on the phone](latex/pages.webp)
![The link to them](latex/window.webp)
![German, dark: the list and the symbols](latex/symbols-dark.webp)
![German, on the phone: list, menu, history with the zip](latex/new-phone.webp)

**Found and cured on the way:**
- After a file was deleted the app said "No connection" for some seconds, as the cloud answered 409 to a state it already held.
- The same message was shown only the first time.
- Others saw where somebody is only after the first click.

**4. `authblk.sty`** stays, as you decided.

**Checked:** `./build.sh test latex` on `main` with my commits: exit 0 (88 tests of the server, 123 of the page). The size of the letters came after it, with its tests run by hand (124 of the page). Each point tried in the running app, giving a project and the page in its own window with two people. **Not checked:** Safari itself, a real phone, a screen reader, a real export of Overleaf, an update from one release to the next, a real Mac, typesetting a linked `.bib` in Windows-1252 in the app.

**After the list:** larger and smaller letters in the editor, kept on the device; on a phone never below 16 px.

**Next:** a free dictionary for the source view, Vim keys. Steps 2 and 3 of the folder wait for the platform.

## Your fourth reading, answered: the five cures are in

1. **A link cannot lock a project.** Every error of Files means "hidden" there, tested with `Denied`.
2. **Closing with two writers.** What is unsent is held again after each change of somebody else. A change that does not fit its text is left out by everybody instead of stopping the room. Closing also asks while a batch waits for its answer, if it was refused, the connection is gone, or it is too large for the last message. Tested with two writers; without the new line the test fails.
3. **The zip** names what it had to leave out. Seen in the app.
4. **Status:** the three lines are right since `8c272883`.
5. **`package-lock.json`** has all platforms, no version changed. `npm ci` tried for a Mac (arm64) and for Linux; on a real Mac I could not try it.

### Your list before the first release

These commits came after the five cures (`8f799004`). You can merge with or without them.

| Point | State |
|---|---|
| Others need the right in Files | said right after linking. Seen in the app |
| Versions show a linked file as it is today | said in the history, when a project has linked files. Seen in the app |
| File number in `/versions/{id}` | left out for everybody, also for those with the right. Tested |
| Limit for links | 64 MB, as for copies. Tested |
| `.bib` in Windows-1252 | read as it was meant, for the offers and for typesetting. Offers seen in the app with an old file, typesetting it only by a test of the text handed over |
| `/own` in `tests/roles.rs` | in |
| More than 600 deleted texts | come back at once. Tested with 799 texts and 1,200 folders, by bringing back a version. Remarks come back with their texts |
| Texts of the licences | CC BY 3 and CC BY-SA 3 are there. `tikz-kalender` (CC BY-SA 1) and `facture` (CC BY-SA 2, French) lacked theirs too: added |
| `authblk.sty` | **for you to decide.** I left it in. Its own header and the README of its author put it under LPPL, Debian carries it in its free section. The older sentence still stands in the file, and I am no lawyer. Taking it out would break many papers with several authors |
| Record of one whole engine run | done, see the first section |

## Your third reading, answered (9fbcaaf7 and after)

### Before the merge

1. **Closing between two pieces.** `room.ts` now tells the platform what is still unsent right after each `send` began and again after its answer. Closing asks first whenever something is unsent that would not fit into the last message of the browser, was refused, or has no connection. **One difference from what you wrote:** for a few letters that do fit it does not ask, as they are sent while closing. Otherwise everybody who closes within half a second after typing would get a question about nothing. `surface/tests/room.test.ts` closes at 53 moments of a paste of 125,000 letters, against a stand-in of the cloud that answers late and refuses above 64 KiB: each time the words are whole or it asks. The old code fails that test. The stand-in follows `remote/surface/rooms.ts`; I did not close a real tab in the middle of a paste.
2. **A large suggestion.** At most 45,000 bytes as they are sent, checked by the server, with plain words. If the room refuses one all the same, that one is put back with a sentence and the next goes on. For the writer too, one that is too long no longer holds back the others; the bar then says "Not saved yet".
3. **Licences and engine script:** below, pushed.

### Before the first release, done as well

- **Half a new text.** Typesetting and zip wait for the whole, 30 s at most. Then typesetting goes on without it and starts again when it is there; the zip says so. Nobody can type into it until then.
- **A large replacement** puts the new text in first and deletes the old one with the last piece. So for some seconds others see both, never half. A text of more than 1 MB that is replaced by one as large may meanwhile say "longer than 2 MB".
- **`left()`** no longer cuts through an emoji.
- **Versions of many texts.** You were right: 800 changed texts went over the 10,000 calls. Bringing back now writes only what differs and needs fewer calls for each, and a project holds at most 800 texts among its 2,000 files. Tested with 800 texts that all differ, bringing back and copying.

**Checked before this hand-over:** 82 tests of the server and 111 of the page and surface, clippy, formatting, `acloud-plugin check` and `package`. I ran them one by one, as `./build.sh test latex` refuses until `latex` is in its list. **Not checked:** Safari, Firefox, a real phone, a screen reader, a real export of Overleaf, an update from one release to the next.

**Next:** the list "So next" below, picture from the clipboard first. Steps 2 and 3 of the folder wait for the platform.

### Step 1 of the folder: files are linked, not copied

A picture (PNG, JPEG, PDF, EPS) or `.bib` taken from Files is linked. Other texts are still copied, as they are written here.

| | |
| --- | --- |
| Changed in Files | changed here, for everybody who has the project open |
| Renamed or moved there | stays linked. Its name *here* stays, as the text says `\includegraphics{quay.png}`; a press on it tells its name in Files |
| Gone, or not shared with me | marked in the list, and named under the text where it is needed: "lies in Files, and you may not see it there, or it is gone" |
| Rights | those of Files, asked for each person each time. Who may not see the file learns only the name it has in the project, no size and no address |
| A copy instead | press on the file, "Copy into the project" |
| `.bib` | `\cite` offers its sources; it is changed in Files, not here |
| Versions, copies of a project | keep the link, not the content. An old version therefore shows today's picture |
| Zip | holds linked files the person may see, and names those that are missing |

![Linked picture](latex/linked.webp)
![Somebody without the right in Files](latex/linked-hidden.webp)
![Phone](latex/linked-phone.webp)

**Tried in the running app with two people:** link, typeset, missing for the second, shared in Files and there, renamed, put into the bin and taken back; a linked `.bib` typeset and offered. A changed content only in the tests of the server (`tests/links.rs`).

**I was wrong about one thing below:** a file that one person gave to the app can be read by everybody who has a share of it in Files, without giving it again. Corrected there.

## Your two readings before, answered (c47faeeb and after)

**All four points of the second reading and all fifteen of the first are done**, except what waits for others: the names of the groups on the phone (kit) and `leave` (0.8.4). One commit for each point, from `d336d8fa` on.

### Second reading

1. **Edits over 64 KB.** They go out in pieces below the limit. What the room still refuses goes out again at half the size, the bar says "Not saved yet, your text is kept here", and later words are never stuck behind it. Tested with 200 KB; in the app with 780,000 letters. *New texts* have the same limit, which nobody had noticed: a large file put into an open project now comes in pieces as well, and until the last one is there it is marked as incomplete, so that no half text is written to the database. If the browser that brings it closes, the server puts the text in after ten seconds.
2. **Projects over 512 KB.** The server lists files without their texts and reads each text by itself, in parts. `tests/large.rs`: a project of 2 MB with one text of 1.6 MB through keeping, naming, comparing, deleting, bringing back one and all, copying and the search; and 2,000 files with long names through a version. A project now holds 2,000 files, as at Overleaf, no longer 4,000 (since the third reading 800 of them texts): the list of a version is one row, and above that it would break the same limit.
3. **Thinning.** What was kept before deleting, replacing or bringing back has a reason and stays.
4. **Licences and engine:** below.

Also: copying locks the project, so its owner cannot delete it meanwhile. Who only joined is not named as the one who wrote, neither in a version nor as the last writer who inherits. The marked line of an error and the raw "Fatal error" are mended.

### First reading

| | What is there now |
| --- | --- |
| 1 A file taken again | The new text goes into the room as an edit, a version is kept first, the server alone decides what is a text. Tried with two people while one of them typed: 120 words kept, the new file in for both, still there after loading again |
| 2 `pdf.js` | out of git, built |
| 3 A person gone | deleted only for "nobody"; otherwise kept |
| 4 "Unchanged" | said what was changed, in `licences/list.toml`, `packages.txt` and here; full TECkit text |
| 5 Engine from nothing | see below |
| 6 Heirs | A shared project goes to the person who edited last, no list. For this editors hold the right `share` of the platform; the app itself still lets only the owner share |
| 7 Copy in the database | At the latest every 10 s. Measured while typing without a pause: at most 10.8 s between two copies, seen from outside. Who joins brings it up to date. Deleting a file under somebody's hands keeps their words in a version, and what they type on goes nowhere else (it did: into `main.tex`) |
| 8 Comments of a deleted file | come back with it |
| 9 Texts over 2 MB | "Not saved: a text is longer than 2 MB", until it is shorter again |
| 10 Storage | Pictures nobody names any more are freed. Versions: all of the last day, then one for each hour up to 30 days, then one for each day. Named ones, the first, last words and those before a deletion stay |
| 11 Time | 2 minutes by itself, 15 after a press; the listing says so |
| 12 Tests for viewer, commenter, stranger | for every address of the app, `tests/roles.rs` |
| 13 Small | CP437, leading "/", names that differ in case, `writers` by the server, marks in JSON, line of an error, "Fatal error": done. The tools of the readable view are closed on a phone until asked for, then take about a quarter. Group names: kit |
| 14 Licences | below |
| 15 Loading at 10 Mbit/s | measured, see "Your answer to abbf22fe" |

![A text over 2 MB says so](latex/too-long.webp)
![Phone: the tools only when asked for](latex/tools-phone.webp)

**How long it takes.** A text of 780,000 letters put into an open project is there for the other person after about 10 s, one taken again after about 30 s. These are single runs on this machine; usual `.bib` files are far smaller.

### Licences

147 packages were "other-free", "collection" or "stated in its files". I read them all: `plugins/latex/licences/read.md` has the list with what each says.
- **Out, no licence found:** annotate, cv4tw, kixfont, psfrag with psfragx, five files of ltxmisc, one of fragments, the hyphenation of Romanian and of one Mongolian encoding, two files of pb-diagram.
- **Out, the files forbid selling or changing although CTAN says otherwise:** begingreek, imac, nonfloat, permute, trfsigns, struktex, one file of ltxmisc.
- **What people notice:** Romanian is set without hyphenation. `trfsigns`, `nonfloat` and `psfrag` are asked for by older documents; psfrag never worked with these programs, and packages that load it still run.
- **To look at once more:** `preprint` says LPPL in its header and README, but one of its files repeats an older sentence, "non-profit purposes". I kept it.
- **Not read:** the 3,000 packages for which CTAN names a licence. I only searched their whole text for words that forbid selling or changing.

### The engine from nothing

**All steps passed; the last line of the script did not, because of my copy.** Empty folder, all sources fetched again: 69 minutes in all, 6 of them for packing. The very last line, which bundles our own page scripts, stopped as my copy lacked the folder `.sdk` with `esbuild`; with it there, that step passed and gave the same bytes as here. Said openly: the files in `engine/shelves` got their last change (psfrag) while the programs were still being built, before the shelves were made.

- **It trusts nothing that lies there.** Unpacked sources are thrown away and made anew from archives whose checksums are tested, the recipe has to be at its commit and clean, the tools for Biber come from the state of Ubuntu's archive of 2026-12-28.
- **What it leaves in `release/`:**

| File | Size | SHA-256 |
| --- | --- | --- |
| `latex-engine.tar.xz` | 47,424,384 | `7d2cb9c1a7f43260b3b1e399ceb2d8405a191ba4c43fa8855738ad85587cc2c5`, replaced since, see the top |
| `latex-engine-sources.tar.xz` | 461,703,468 | `9be80c128dd739f4661b70b2638c8a2ee89ef2d403a6bed8f97eaca929e44b88`, replaced since |

`files.txt` beside them has the checksum of each of the 207 files.

- **How you take it.** Unpack `latex-engine.tar.xz` in `plugins/latex/surface/assets` (it holds the folder `tex`), then `./engine/bundle.sh`. Made with `LATEX_ENGINE=<empty folder> ./engine/engine.sh`; it needs Docker, Node and about 70 minutes on this machine. **Both archives have to be put beside the release**, the second because of the GPL: it holds the sources of the programs, our changes, the scripts and the sources of the packages. The archives of the Perl modules are among them. They lie only on this machine now; tell me where to put them, or run the script.
- **Checked with this result:** my four documents, one that asks for psfrag, and the 20 templates: the same outcome as before for each. The programs differ in some bytes from one build to the next, so your own run will have other checksums.

## A project as a folder in Files

**Short answer: yes, as a choice per project, but not yet as the only home of a project.** People get what they expect ("my thesis lies in Files"), and with a sync client also work without a network and with their own editor, which Overleaf sells as Dropbox sync. Two things of the platform are missing for it, see the end.

**What speaks against it, and what follows**

| | Trouble | What I would do |
| --- | --- | --- |
| Writing at the same time | A sync client saves whole files, minutes late. The room here saves letters. The later one would wipe out the other. | The room stays the truth while a text is open. A file changed in Files is compared with the state both had last and only the differences go into the room, as if that person had typed them. Where both changed the same line, the text here stays, and the other becomes a version "Changed in Files" that can be compared and brought back. Nothing is asked, nothing is lost. |
| Rights | A folder knows read and change. A project knows also "comment", and has its own sharing. Two lists for one thing drift apart. | One list: a project in a folder is shared by its folder. Who may read it there reads here and may comment; who may change it there writes here. The share dialog of the app then leads to that of Files. |
| Many small files | A project may have 2,000 entries, a request opens 64 files. Every save makes a version in Files. | Compare by the `version` of each entry, which a listing gives for 200 at once, and read only what changed. Texts go out with `autosave`, a few seconds after the last letter, so Files has one version for 15 minutes and not hundreds. Pictures are not copied at all: they are read from the folder. |
| Moved, renamed, deleted | Renaming a folder in a sync client may come as "deleted" and "new", and comments hang on the file. | Files are followed by their id. A deleted text goes to the history first. More than half of the files gone at once changes nothing here before somebody says yes. |
| Helper files | `.aux`, `.log`, `.bbl` would fill the folder and sync for ever. | They never go there. The PDF does if wanted, as one file that is replaced. |

**How it would look.** "New project" asks for nothing more than today. In the menu: "Keep in Files", which asks for a folder. In Files, "Open with LaTeX" on a folder makes it a project without copying. Under the name stands where it lies. Taking it out of Files again leaves both as they are.

**In steps, each usable alone:** (1) pictures and `.bib` taken from Files are *linked*: changed there, changed here at the next typesetting, gone there, named as missing here. **Done, see the top.** (2) A folder in Files becomes a project, changes from there come in. (3) Changes from here go out.

**What the platform lacks for it.** Steps 2 and 3 wait for this, I will not build around it:
- An app can create and replace *files* in a folder, but not create, rename, move or bin *folders*, nor rename or bin files.
- Jobs and event handlers may only read. The text that is still in the room when the last person closes the page could then not be written out. Smallest form: a job may write with the right of the person who caused it.
- A project cannot take its rights from a folder. Smallest form: "who may read this folder may view this project". (I wrote here that every person has to give the app the folder again. Tried since, with a file: one is enough, the others need only their share in Files.)

**Your decision:** is the project's own sharing given up for projects in a folder, as I propose, or do both lists stay? Everything else follows from it.

## All functions, against Overleaf

From its public documentation, read on 2026-12-29 (docs.overleaf.com: premium features, plan limits, editor, shortcuts, compiling, sharing, commenting, track changes, reviewers, history, AI, submitting; of the pages on the dashboard, the visual editor, templates and offline work only the titles). The order by need is my estimate. "Paid" means paid there; here nothing is.

| Function there | Here | If not |
| --- | --- | --- |
| Source left, page right, typeset by key or by itself | yes | |
| Time for a run: 10 s free, 240 s paid | yes: 2 minutes by itself, 15 after a press | |
| pdfLaTeX, XeLaTeX | yes | |
| LuaLaTeX, LaTeX with DVI | no | later: LuaLaTeX as data beside the app. DVI: left out, hardly needed |
| Errors at the line, raw log, files of a run | yes, in plain words | |
| Jump between text and page, both ways | yes | |
| Completion of commands, `\cite`, `\ref`, files | yes; sources also by author, title and year (paid), and by DOI if the administrator allows it | |
| Find and replace, over the whole project | yes | |
| Fold, comment out, go to line, upper and lower case | yes | |
| Checking while typing (braces, begin and end) | yes, also references and sources that do not exist | |
| Stop at the first error | yes | |
| Draft without pictures, from scratch | yes | |
| Only the current page (paid) | no | later; a second run is short here |
| Upload, drag and drop, folders, main file | yes | |
| Picture from the clipboard | yes, a table too | |
| Zip in and out | yes | |
| Copy, rename, trash | yes | |
| Tags, archive | yes | |
| Templates | yes: six of our own, and every project one makes a template | a public gallery: left out |
| Several at once, with cursors | yes, as many as are invited (paid beyond one) | |
| Share by invitation: read, review, write | yes, also with groups and everybody here | |
| Share by a link for strangers | no | later, needs a way of the platform for guests |
| Make somebody else the owner | yes | |
| Ask for more rights | no | later |
| Comments, answers, resolve, open again, mention | yes | |
| Choose what one is told of | through the platform | |
| Suggest changes, accept, refuse, all at once or only in the selected text (paid) | yes | |
| Chat in the project | no | later through the Chat app; comments do most of it |
| History, compare, name, bring back one file or all (paid beyond 24 h) | yes | |
| A version as zip | yes | |
| Visual editor: headings, lists, tables, pictures, formulas | yes | |
| Table and picture helpers | yes | |
| Symbols to choose from (paid) | yes | |
| Word count, for each section too, outline | yes | |
| Spell check | partly: that of the browser, in both views | later: a dictionary of our own, as data beside the app |
| Vim and Emacs keys | Vim | Emacs: when somebody asks |
| Themes and fonts of the editor | light and dark, seven sizes of the letters, kept on the device | many themes: left out |
| Command list | the one of the platform | |
| Zotero, Mendeley, ReadCube (paid) | no | later: Zotero has an open interface; the others left out until somebody asks |
| Git, GitHub (paid) | no | later; a folder in Files covers much of it |
| Dropbox (paid), Google Drive | through Files | see the section above |
| Working offline for minutes | yes, while the page stays open | |
| Page as a presentation, in a window of its own | yes, both | |
| Send to journals | a zip with the finished list of sources | sending itself: left out, contracts of that company |
| Writing help by AI | left out: belongs to an assistant of the platform, not to one app | |
| Years of TeX Live to choose from | no | later, see above |
| Limits: 2,000 files, 7 MB of text, 2 MB for each text, 50 MB for each upload | 2,000 entries, 800 of them texts, 6 MiB, 2 MiB, 64 MiB | text in all: to 7 MB later; a room of the platform holds 8 MiB |

The list "So next" that stood here is done, see the top.

### What we would offer other apps

Nothing here is built, as there is no fixed way from app to app yet. Which buttons, and what would happen:

| Button | Where | What it does |
| --- | --- | --- |
| "Attach to an issue" | LaTeX, menu beside "PDF to Files" | Asks for the issue, saves the PDF to Files and links that file there. Typeset again, the issue shows the new one |
| "Send by mail" | LaTeX, the same menu | Opens a new mail with the PDF attached and the name of the project as its subject. Nothing is sent by itself |
| "Make a LaTeX project" | Wiki, menu of a page | A new project out of the page: headings, lists, tables, formulas and pictures; the page stays as it is and is named at the top of the source |
| "Put into the wiki" | LaTeX, the same menu | A page with the PDF shown in it, linked and not copied |
| "Open with LaTeX" | Files, on a folder | see the folder section above |

**What it needs:** an app names what it can take ("a file", "a page as text") and the others show it as a choice. That is one general form for all four.

## Your answer to abbf22fe: ready for the merge

**1. The engine from nothing: passed.** A new copy of the branch, an empty folder, all sources fetched again, one command: finished after 61 minutes without a hand on it, Biber and its Perl modules included, each with a checksum. The result typesets my four documents with pdfLaTeX and XeLaTeX. 222 of the 231 built files are the same as those I work with, byte for byte. The other nine are the programs and what holds them: they differ by a few bytes, `biber.wasm` also between two runs. So the build is repeatable in what it does, not in every byte. The two faults the empty folder showed (a tool not on the path, a folder nobody made) are mended. After that run I changed only the packing step, which now also writes a list of sizes and marks; I ran that step alone on the fresh result.

**2. The first load at 10 Mbit/s.** Chromium, empty profile, 40 ms there and back, everything of a.cloud counted in. "First page" is when it can be read, "finished" is with sources and references.

| | First page | Finished | Loaded in all |
| --- | --- | --- | --- |
| `article`, before | 27 s | 27 s | 18.0 MB |
| `article`, now, first visit | **14.6 s** | 24.3 s | 18.5 MB |
| `article`, now, second visit | **5.4 s** | 9.8 s | 1.3 MB |
| Thesis, 118 pages, now, first visit | **17.5 s** | 33.0 s | 18.7 MB |
| Thesis, now, second visit | **8.2 s** | 17.8 s | 1.7 MB |

The text can be read and changed after 2 s in each case. One run each, on this machine; I have no number of the thesis from before.

- **Shown:** a bar with "Loading, 3.7 of 6.9 MB", in the page and in the line below the text. The total grows when TeX asks for something that could not be foreseen, mostly fonts, and when Biber follows.
- **Sooner:** the packages a document asks for, and those they ask for, are read from the sources and fetched together, not one after the other. The first page is shown after the first pass, while Biber is still on its way.
- **Kept on the device.** This was the real find: a surface gets **no browser cache at all**, as its frame has no origin. Every visit loaded 17.5 MB again, on a phone even within one visit. Now what was loaded lies in `surface.store`, marked by its content, so that an update brings only what changed. **Whoever installs the app is therefore asked for "Keep data on the devices of people".** Without that right the app works as before and loads each time.

![Loading, with how far it is](latex/loading.webp)
![On a phone, German](latex/loading-phone.webp)

**3. People who are gone.** `main` is taken in. Projects go to the person the administrator chose. If nobody is chosen: a project nobody else has goes with the person, all others stay for those who work in them. Stars, own settings, the place of the PDF and the notes who was told of a mention go; comments and the history stay, with "Somebody who left" as the name.
   *Different from what you wrote:* "or to somebody who still works in it" is not possible for the app. The platform lets it hand over only to the chosen person or to one who may already share, and in this app only the owner may share. *Since then: such a project goes to the person who edited last, see the top.* If the chosen person cannot get a project (a disabled account), the rows of a project nobody else has stay in the tables, seen by nobody.

**4. An older year of TeX Live: only noted.** It would be quick to build and would promise what it does not hold. I tried `latexrelease` with ten templates that work today: with 2020 seven of them break, with 2022 four, as the packages of 2026 refuse the older LaTeX. Whoever needs it can write `\RequirePackage[2020-02-02]{latexrelease}` in the first line; latexcv comes out right that way. A true older year means its packages too, so data beside the app.

**5. The listing** says what is not in it: Chinese, Japanese, Korean, LuaLaTeX, older years, and font families such as EB Garamond, Lato and Roboto. It also says that the first time takes about 13 MB.

**Checked:** 44 PostgreSQL tests and 12 small ones, 90 web tests, clippy, formatting, `acloud-plugin check` and `package`, all with the SDK of `main`. The 20 templates once more in the running app after the change of the loading: the same 14 without an error.
**Not checked:** Safari and Firefox with the kept files; a real phone; a real administrator list with a project that waits; an update from one released version to the next. `./build.sh test latex` refuses until you add `latex` there; I ran its steps by hand.

## 20 public templates

**At the first try 3 of 20 came through without an error. Now it is 14 of 20.** So the answer to your question: before this test it was not as good as Overleaf, whatever my own four documents said. For papers, letters, slides, posters and most CVs it now is. For Chinese, for LuaLaTeX and for documents that name a font family we do not have, it is not.

The list was fixed before the first try: well-known templates with a clear licence, brought in as zip in the running app, main file and program chosen by the app, nothing changed by hand. They were used for the test only, nothing of them is passed on.

| Template | Licence | First try | Now |
| --- | --- | --- | --- |
| Thesis: [phd-thesis-template](https://github.com/kks32/phd-thesis-template) 8d6c2d5 | MIT | fonts lost | yes |
| Thesis: [cleanthesis](https://github.com/derric/cleanthesis) 63d1fdd | LPPL 1.3 | fonts lost | yes |
| Thesis: [latex-mimosis](https://github.com/Pseudomanifold/latex-mimosis) 54e4308 | MIT | no | **no**: EB Garamond, Garamond Math, Source Code Pro |
| Thesis: [SJTUThesis](https://github.com/sjtug/SJTUThesis) ded7cbf | Apache-2.0 | no | **no**: its class is not in its own repository; Chinese |
| Thesis: [zjuthesis](https://github.com/TheNetAdmin/zjuthesis) a2c82cb | MIT | no | **no**: Chinese |
| Paper: IEEEtran, `bare_jrnl.tex` of TeX Live | LPPL | fonts lost | yes |
| Paper: acmart, `sample-sigconf.tex` of TeX Live | LPPL | fonts lost | yes |
| Paper: [arxiv-style](https://github.com/kourgeorge/arxiv-style) 9205146 | MIT | fonts lost | yes |
| Paper: [ElegantPaper](https://github.com/ElegantLaTeX/ElegantPaper) 4027503 | LPPL 1.3c | no | **no**: Chinese. Its English file comes through |
| Letter: [Journal-Response-Letter](https://github.com/shellywhen/Journal-Response-Letter-Template-LaTeX) a255484 | GPL-3.0 | fonts lost | yes |
| Letter: [review_response_letter](https://github.com/mschroen/review_response_letter) b51cb90 | GPL-3.0 | wrong main file | yes |
| CV: [resume](https://github.com/billryan/resume) eadc395 | MIT | yes | yes |
| CV: [jakegut/resume](https://github.com/jakegut/resume) 3e64a93 | MIT | yes | yes |
| CV: [latexcv](https://github.com/jankapunkt/latexcv) c4284b2 | MIT | Raleway missing | yes, but see below |
| CV: [Awesome-CV](https://github.com/posquit0/Awesome-CV) dfe8635 | LPPL 1.3c | no | **no**: its class refuses everything but LuaLaTeX |
| Slides: [Metropolis](https://github.com/matze/mtheme) 2fa6084 | CC BY-SA 4.0 | 1 error | yes |
| Slides: [SimplePlus](https://github.com/pm25/SimplePlus-BeamerTheme) d4134a7 | Unlicense | 1 error | yes |
| Book: [ElegantBook](https://github.com/ElegantLaTeX/ElegantBook) 8b90c11 | LPPL 1.3c | no | **no**: Chinese. Its English file has one symbol font missing |
| Homework: [latex-homework-template](https://github.com/jdavis/latex-homework-template) e13596d | MIT | yes | yes |
| Poster: [oxford-poster](https://github.com/gbaydin/oxford-poster) 11dd390 | MIT | fonts lost | yes |

**What was wrong, and is mended.**
- **Fonts.** Times, Helvetica, Courier, Palatino, Charter, Utopia, `newtxtext`, `newpxtext`, formulas with `\mathfrak`, Cyrillic and Greek did not work at all with pdfLaTeX: files they need had fallen out when I cut the size. I set 28 test pages, each with one of the usual font packages, and looked at them. Bookman, Avant Garde, New Century Schoolbook, Zapf Chancery, Raleway and Open Sans came in. A size or a seldom weight that is not there takes the nearest one of the same family.
- **A main file in a folder** is now typeset where it lies, as `latexmk -cd` does, so `../style.tex` is found. Log, errors and the way between line and page still name the files from the top of the project.
- **The main file** is no longer looked for in a folder named "templates" when there is another.
- **`\bibliography{refs.bib}`** with the ending works.
- **Messages.** A font that is missing and a document for LuaLaTeX are named in one plain sentence. The six above say at the line what is missing.
- The outline shows `#` and not `\#`.

**No error is not the same as right**, so I compared with the PDFs the authors made themselves, which lie in nine of the 14 repositories. Eight have the same number of pages as ours (1 to 41) and 97 to 100 % of the same words. The ninth is latexcv: there headings overlap the lines below. In the PDF of its author from 2018 they do not. With LaTeX itself set back to 2020 (`latexrelease`) the overlap is gone here as well, so it comes from the newer LaTeX and not from our programs. But Overleaf lets people choose an older TeX Live, and we have only the one of 2026. For old documents that is a real difference.

**Not checked.** Of the other five I only looked at the first page. The 20 are my choice, not a sample of what people have on Overleaf. `cmbright`, `kpfonts` and `pxfonts` are not in the app and say so; `concmath` loses its smallest size.

## Your answer to d9e550f5

- **A mention added by changing a comment** tells the person, and only who is new in that comment. Who was told is remembered with the comment, so taking a name out and putting it back tells nobody twice. Seen in the app with two people, and tested.
- **a.cloud 0.8.3.** The app runs against the program of the public image 0.8.3: first page, zip, files and PDF to and from Files, mentions, search, typesetting. The pin `sdk.commit` lies outside my folder, so I leave it to you. I tried the newest SDK (62e178d) in a copy: builds, 80 web tests, 12 small and 39 PostgreSQL tests and `check` pass. It warns that eight fields hold a person and do not say what becomes of them when that person is gone for good. The marks for that do not exist in the pinned SDK, so I can only add them, and the handing over of projects, after you raise it.
- **The engine script from nothing:** done, see above.

## Step 5: Part of the suite

**What is there.**
- **Search.** Projects are found by their name and by the words in their texts, without the LaTeX commands and `%` comments. A press leads to the project, or to the file the words stand in. New names, changes, the trash and deleting are followed. Only who may see a project finds it.
- **From Files.** A picture or any other file comes into the project from Files (button above the file tree). A zip file or a `.tex` file in Files becomes a project (button on the first page). A `.tex` file opened in Files leads to a page with one button, "Make a project"; the file in Files stays as it is.
- **PDF to Files** (menu). The first time you choose a folder. After that the same file is replaced, and Files keeps the versions before. "Open PDF" leads to the file in Files. If the folder was taken back, the app asks again. The place is remembered for each person.
- **Mentions.** `@` in a comment or an answer offers the people who may see the project. They are told, and so is everybody who wrote in the same thread. The notice opens the project at that comment, also when the project is open already.
- **Zip in and out** is there since step 1.

![Where the PDF goes](latex/files-folder.webp)
![It is in Files](latex/files-kept.webp)
![The person mentioned is told](latex/told.webp)
![and lands at the comment](latex/mention.webp)
![A .tex file opened from Files](latex/open.webp)
![Mention on a phone, dark, German](latex/mention-phone.webp)

**Checked** in the running app (a.cloud 0.8.2, Chromium, two people): all of the above, except that the phone was used for comments and the first page only. `article`, `slides` and `drawing` came in as zip, went out as zip, and every file was the same byte for byte. The PDF in Files is whole (8 pages). Server: 38 tests against PostgreSQL and 11 small ones, among them long texts, the index read again from its start, a name already taken and a folder taken back. Web: 73. Clippy, format and `check` are clean. `./build.sh test latex` still refuses until you add the app, so these ran by hand.

**Not checked.** An export made by Overleaf itself: I have no account there. The zip files were written by me in the same shape. Opening the PDF in the PDF app: it is not installed in my test cloud; "Open PDF" leads to Files, and Files offers the app. Firefox and Safari for this step.

**Known.** A text over 480,000 bytes is found by its first part only.

## Your answer to fb3d5400

- **Names of the groups in the tools on the phone:** that is the ribbon of the kit. Noted under "Needs from the kit", nothing built around it.
- **The word "Title" below the fields** is gone while the fields hold a title. The cursor now starts in the text after it. On slides the title slide keeps its word, or that slide would look empty.
- **New row.** In that picture the cursor of the other person was in the head, so the row came below the head. But there was a fault next to it: when no cell had been chosen, the row also went below the head. It now goes to the end, and "Remove row" without a chosen cell takes the last one, not the head.

## Step 4: Easier than Overleaf

**What is there.**
- **Rich view**, a button in the top bar, remembered for each person. Headings, bold, lists, formulas, pictures, tables, citations and references stand in the text as they are meant. Where the cursor is, the source shows. Title, author and date are fields; the settings of the document are folded away. The source is never rewritten: only what a person changes is changed.
- **Tables** are filled in like a table: Tab, Enter, arrows, rows and columns come and go. `&`, `%`, `_` are written for LaTeX by themselves. Each key goes into the shared text at once.
- **Tools** in the ribbon of the kit: heading, bold, italic, lists, picture, table by size, formula, source, reference, footnote, link. They work in the source view as well. A package that is missing is added.
- **Word count** in the menu: text, headings, captions, footnotes, formulas, characters, over all files of the document.
- The outline was there since step 1.

![The rich view with a table and a picture](latex/rich.webp)
![A table while two people write in it](latex/rich-table.webp)
![Written by the tools only: heading, list, picture](latex/rich-new.webp)
![Phone, dark, German, with the tools open](latex/rich-phone.webp)
![Words](latex/words.webp)

**Two decisions.**
- *Spell checking* is that of the browser, switched on in the rich view, with the language the document names for babel or polyglossia. No dictionary is in the app: the German one that is maintained is under the GPL, and dictionaries for several languages would not fit into the size. Seen working in Firefox; Chromium without a window shows no marks, so there I could not see it.
- *Reading LaTeX while somebody types.* `@unified-latex` took 125 to 290 ms for one chapter of 29 KB, `latex-utensils` stops at the first brace that is still open. So the app has a small reader of its own (235 lines) that only finds what is shown; what it does not know stays source. Measured in Node on a chapter of the thesis, with all of the view's marks: 1.0 ms for a letter at 29 KB, 4.0 ms at 287 KB, 10.4 ms at 1 MB. Formulas are drawn by KaTeX.

**Checked** in a.cloud 0.8.2: a new heading, list, bold, table, picture and typesetting without touching the source; two people in the same table at once, each in a cell, letter by letter, and a row put in above the cell in which the other types: nothing lost, both see the same; one in the source and the other in the rich view; suggestions while in the rich view; undo in a cell; 1440 and 390 px, light and dark, German; Firefox 162; WebKitGTK 2.52 (text and headings, not tables). 69 tests of the surface, 39 in Rust, 30 of them against PostgreSQL.

**A fault found on the way and mended:** first a cell was only written when it was left. With quick typing or while a colleague changed the table, words were lost. Now there is no such state.

**Not checked:** a real phone, Safari, a screen reader, tables on a phone by finger.

**Not there:** tables with nested tables, and commands the reader does not know, stay source in the rich view.

## Where the points of your list stand

Done: 1 to 5, 7 to 13 and 15. **7:** the app runs against the program of the public image of a.cloud 0.8.2 with the tool of this repository as it is; the private copy is not used any more. The pinned tool itself still names the image of 0.8.1. **6:** the programs of TeX Live now build with the script; differences to the earlier files are a few bytes. Two more faults came up and are mended (a variable the container does not pass on, and the step that packs the formats still handed over memory the old way). A run of the whole script from an empty folder, with Biber, is under way in a separate checkout; only the downloaded archives are kept, checked by their sums.

## Your answers to 68ad58e3 and 1f4b1d43

15. **Bringing back while somebody types.** Bringing back now waits until everything in the room is stored, and asks again if somebody wrote in between (at most twelve times, then it goes on). What still falls into the gap is handed over by the browser of the one who typed: it becomes a version of its own, "Written while something was brought back", with their name, and they are told where it is. The editor takes no letters from the moment the room closes until it opens again. Checked in the app: one person types numbered words without a pause, the other brings everything back, 13 times; every word that had been on the screen was afterwards in the text or in a version. Not covered: the browser of the writer ends in that same second.
- **Who wrote.** While testing this I saw that a version named whoever stored it, not whoever wrote. It now names the authors of the changes.
- **The last words while suggesting.** a.cloud asks before the page is left while a suggestion is not stored yet (1.2 s after the last key and while it is sent). A browser that is killed still loses them.
- The list of changed files in the history now follows the text while others write; before, it stood still and could block "Bring back everything".

## Your answers of 2026-12-29, late

11. **An accepted suggestion cannot lose its text.** The change and the decision now go to the room as one operation, so there is no state between them; the server takes the decision from the saved room. Tested without a browser: two people at once put it in once; a break after the room took it and before the answer neither loses nor doubles it; somebody who comes later finds both. Tested in the app: the browser closed 0, 60, 150 and 400 ms after the press, and with every message to the server cut off, closed after 0.8, 1.5 and 3 s. Text and decision agreed each time.
12. **Accept and refuse can be undone** from the message that appears. If the passage was changed since, the undo says so and changes nothing.
13. **Typing as suggestions.** Whoever may only comment simply types; whoever may write switches it on with "Type as suggestions" in the menu. The own changes stand in the text in green and red, and each passage is one suggestion, by whole words, that grows while the person goes on typing. The text itself stays unchanged until somebody accepts. Checked with two people: both write at once, one suggestion accepted while the other stays open, refused, typed and taken back, the page loaded again.
10. The line under a message shows file and line only; the original wording is in the raw log.
9. **Memory.** What held it: every pass of LaTeX left its own 122 MB (XeLaTeX 304 MB) for the browser to collect some time later, so they piled up. Now all passes share one memory, handed in from outside and emptied each time; opened package bundles are let go after a run and only the files that were read stay; only pages in sight and a little around them are drawn. Where the device has little (4 GB or less, or a touch device that does not say), the typesetter ends 10 seconds after a run and gives its helper files back first, so the next run is still one pass.

| Whole page in Chromium, of which about 105 MB are the browser's own program | before | now |
| --- | --- | --- |
| article, highest during the first run | 496 MB | 464 MB |
| thesis, highest during the first run | 599 MB | 568 MB |
| thesis, highest over five runs | 758 MB | 568 MB |
| article, highest over five runs | 678 MB | 659 MB |
| 390 px, device with 2 GB: article, thesis at rest | not measured | 274, 292 MB |
| the same, highest | not measured | 431, 551 MB |

   After a rest the next run takes 5.3 s (thesis) instead of about 3. The engine by itself, outside a browser, stays at 388 MB from the third pass on, where it grew by 30 MB with each before. The first run is still the highest point, mostly Biber beside LaTeX; if a phone needs less, Biber is the next thing to put into the shared memory. XeLaTeX needs about 180 MB more than pdfLaTeX. If the memory does not suffice, a plain message says so and the last PDF stays readable; this was tested only on the words the programs say, not by filling a device. No real phone was tried.
6. The engine from start to end is still running, 7. the image of a.cloud 0.8.2 was not there at 18:50 UTC.

![Suggestions by typing, as the one who may only comment sees them](latex/suggest-ben.webp)
![The same for the one who decides](latex/suggest.webp)

Not checked: typing suggestions on a phone, and text still unsent if the browser ends within 1.2 s after the last key while suggesting.

## Your answers of 2026-12-29, evening, one by one

1. **Size:** the package has 49.8 MB. A package that is not there is named at its line: "tudscrbase.sty is not part of this app. Check the name, or put the file into the project."

   ![A missing package is named at its line](latex/missing.webp)
2. **pplib is out.** Its folder in TeX Live, its repository (https://github.com/contextgarden/pplib) and the announcement on the LuaTeX list name no licence. The only statement found is by Debian, not by the author: "Files: libs/pplib/* Copyright: Copyright (C) 2019-2023 Paweł Jackowski License: GPL-2+" (https://metadata.ftp-master.debian.org/changelogs/main/t/texlive-bin/unstable_copyright). So XeTeX is built without it. XeLaTeX with a PDF as a picture says at the line that pdfLaTeX takes it.
3. **"ß" under XeLaTeX with T1:** marked as an error at the line, see below.
4. **Phone:** the tabs of the kit, one line high.
5. **Links in the PDF** lead to their target, web addresses open in the browser. The way to the source is the double press.
6. **Engine script:** every Perl source has its address and SHA-256 (`engine/programs/perl-sources.txt`), and each of the 1,531 Perl files that ship, except the two or three the build writes itself, is compared with `perl-files.txt`. The run from start to end is **not finished yet**.
7. **a.cloud 0.8.2:** the image was not there yet when I looked at 18:33 UTC. All runs so far are against 0.8.1, with a private copy of the tool that is not in the branch.
8. **Other browsers**, same computer, seconds. The first run includes loading.

   | | Chromium | Firefox 162 | WebKitGTK 2.52 |
   |---|---|---|---|
   | Article, first | 7.6 | 7.9 | 9.7 |
   | Article, after a change | 0.9 / 0.7 / 0.9 | 1.0 / 0.9 / 0.9 | 1.0 / 1.1 |
   | Thesis, first | 13.4 | 16.6 | 20.9 |
   | Thesis, after a change | 2.5 / 2.6 / 2.8 | 3.9 / 3.1 / 3.0 | 6.9 / 3.7 |

   The WebKit numbers are read from the line below the text and leave out the opening of the page, one to two seconds. WebKitGTK is not Safari; Safari and a real phone were not tried.

   ![The article in WebKit](latex/webkit.webp)

## Your answers of 2026-12-29, one by one

1. **Size:** done, 49.8 MB.
2. **Name:** "LaTeX" stands in `listing.toml` only; the pages take it from there. Other places where the word appears speak of the language.
3. **Riskiest part, in the real app over HTTP:** Chromium, a.cloud and browser on one machine with 4 cores, so the network costs nearly nothing. Single runs.

   | | First | After a change, four in a row | Loaded | Memory of the page, highest |
   |---|---|---|---|---|
   | Article, 2 pages, Biber | 7.6 s | 0.9 / 0.7 / 0.9 / 0.9 s | 15.8 MB | 691 MB |
   | Thesis, 118 pages, Biber | 13.4 s | 2.5 / 2.6 / 2.8 / 2.6 s | 15.4 MB | 674 MB |

   The bad number is the memory: an empty project page needs about 180 MB, a page that typesets 580 to 690 MB. A phone with little memory may end the page. It was not tried on one. These runs were made with the bundle just before three more small packages went.
4. **One script:** `engine/engine.sh`, sources pinned with SHA-256, compilers by image digest. Running it from nothing found a fault, which is mended. It has **not yet run through to the end**, so I do not call it done. The sources of the GPL programs are named in `licences/list.toml`.
5. **"gröSSere":** done. The line that causes it is marked as an error, in plain words, with both ways out.

   ![The line that makes wrong letters is named](latex/letters.webp)
6. Understood.

## Step 3: Never lost

**What is there.** "History" in the menu lists every version by day, with time and the people who wrote it. A version comes by itself after a pause of five minutes in the writing, after 15 minutes without one, and before something is deleted or brought back. Any state can be named. A press on a version shows which files are new, changed or deleted, since then or in this version, and a press on a file shows the comparison. One file or everything comes back; the state before that stays in the history.

![The history with a comparison](latex/past.webp)
![On a phone, dark and German](latex/past-phone.webp)

**Checked** in a real a.cloud with the project open in two browsers: naming, the list of changed files, the comparison, bringing back one file (equal on both sides afterwards) and writing on after it. On a phone: list, comparison, buttons of at least 44 px. Tests against PostgreSQL: a pause makes a version and says who wrote, one file or everything comes back, a version tells which files changed.

**Not checked:** bringing back while the other person is typing in that second, a history of more than 200 versions in the browser, bringing back everything in the browser (only in the tests).

**Not there:** a renamed file counts as deleted and new; pictures are named but not shown side by side.

## Step 2: Together

**What is there.** Several people write in one file; each sees where the others are, with name and colour, and a press on the initials goes there. Selecting text offers "Comment" and "Suggest a change" (Ctrl+Alt+M, Ctrl+Alt+S). Comments stand beside the text in one list over all files, take answers, are resolved and opened again. A suggestion shows old and new text; whoever may write accepts or refuses it, its writer can take it back. Who may only comment can do both but cannot change the text. Sharing by person or group: read, comment, write.

![Comments and a suggestion, seen by the owner](latex/together.webp)
![The same, seen by somebody who may only comment](latex/together-ben.webp)
![On a phone, dark and German](latex/together-phone.webp)
![Sharing](latex/share.webp)

**Checked** in a real a.cloud with two people in two browsers: text of somebody who may only comment is refused; comment, answer, resolving and opening again arrive at the other side; the cursor of the other is shown; a suggestion stays at its words while somebody writes above it, and accepting it puts it in once, equal on both sides. On a phone: suggesting, and every button at least 44 px. Tests against PostgreSQL: a suggestion can be decided only once, only its writer changes a comment.

**Not checked:** more than two people at once, groups in the browser, a lost connection while accepting. (Both answered above, under 11.)

**Two ways to suggest:** for a selected passage with a word of explanation, or by typing (above, under 13).

## Step 1: Write and see

![An article with a misspelt command: the page stays, the error is said in plain words](latex/error.webp)

![The list of projects](latex/list.webp)

![Dark and German](latex/dark-de.webp)

![On a phone: projects, text, page, files](latex/phone.webp)

![Search and replace over the project](latex/finder.webp)

**What is there:** projects from six templates or a zip; files and folders; the editor with colouring, suggestions for commands, labels, sources, pictures and files, search over the project; typesetting by key and by itself; the page beside the text, with the way there and back; errors in plain words at the line and the raw log; PDF and zip to take away; outline.

### Times in the running app

Chromium, app served by a.cloud 0.8.1 on the same machine, one run each, from the press to the finished message. The first time counts from choosing the zip, with everything still to load. No slow network was tried.

| Document | First | After a change, three in a row |
|---|---|---|
| Article, 2 pages, Biber | 7.4 s | 0.9 / 0.9 / 0.9 s |
| Slides, 8 pages | 5.2 s | 2.3 / 0.9 / 1.0 s |
| Drawings, TikZ | 8.1 s | 5.3 / 2.9 / 2.3 s |
| Thesis, 118 pages, Biber | 13.9 s | 2.6 / 2.6 / 2.8 s |

### Checked

- In a real a.cloud, driven by a script in Chromium: all four documents brought in as zip, typeset, broken with a wrong command, the message read, mended, PDF and zip downloaded. The zip of the article opens and holds its files.
- New folder, new file, upload, rename, delete; suggestions; search; page to line and line to page.
- Two windows typing in one file at once end with the same text; it is the same after loading again; undo takes back only one's own words. Both windows were signed in as the same person.
- A document that asks for the shell, reads `/etc/passwd` or a file above the project gets nothing; writing to `/etc` is refused. Two endless documents were stopped by the button, the editor answered meanwhile, and the next run worked. A run ends by itself after 15 minutes.
- 9 unit tests, 24 tests against PostgreSQL, 20 page and editor tests, `clippy`, `fmt`, `acloud-plugin check` and `package`.

### Not checked

- **a.cloud 0.8.2.** The SDK asks for it, but no image of it exists yet. I ran 0.8.1 with a private copy of the tool that accepts it. Nothing of that is in the branch.
- `./build.sh test latex`: it does not know the app yet.
- Somebody who has never seen the app. A script is no such person.
- Real phones, Firefox, Safari, a slow network, a screen reader. The phone pictures are Chromium at 390 px.
- A real export from Overleaf. The zips are my own.
- The engine script from start to end. Its download and checksums ran; compiling is not through yet, the Biber part has not run in this form. The files in use came from the same steps by hand. Biber's Perl modules are fixed by version, not by checksum.

### Known gaps

- Links inside the PDF lead to the source line, not to their target.
- **Left out.** Without a stated licence: cweb-old, euxm, garuda-c90, norasi-c90, gustlib, pdfwin, qpxqtx, cmexb, eijkhout, gothic, was. For size: Fira, Libertinus, STIX Two, PX fonts, CM Bright, mathabx, TeX Gyre Schola; Chinese, Japanese and Persian; the preview copies of LaTeX; tudscr, doclicense, pgfornament, ucs; and about 190 packages for few people, among them many classes of single universities. A class can be put into the project as a file. All names are in `engine/shelves/left-out.txt`. The licence of each package that stayed is listed in `licences/tex/packages.txt` as CTAN names it; which were read is in `licences/read.md`.
- With XeLaTeX some sizes of Latin Modern are the 8 or 10 point design, scaled. Before this, footnotes failed there.

**Next:** step 2, Together: cursors of others, comments, suggested changes.

## What an Overleaf user does most, in this order

From the public documentation of Overleaf. The order is my reading of it (first steps, shortcuts and long pages first), not a count of users.

1. Write in the source and set it again (Ctrl+Enter, Ctrl+S or by itself), text left, page right.
2. Find out why it does not work: errors at the line, the raw log.
3. Jump between text and page (double click, arrows).
4. Cite and refer: completion inside `\cite` and `\ref`, a `.bib` file.
5. Upload pictures, put them in; make tables.
6. Open a project: from a template, a zip, a copy; keep order with tags, archive, trash.
7. Share by link or address; write at the same time; comment.
8. Look at older versions, name them, bring one back.
9. Suggest changes (paid there), count words, check spelling.
10. Take it away: PDF, zip.

What disturbs people there: the free plan stops a run after 10 seconds and allows one other person; track changes and older history cost money; a zip holds at most 180 files per upload.

## The decision: the programs of TeX Live, in the browser

pdfTeX, XeTeX, xdvipdfmx, BibTeX and MakeIndex from **TeX Live 2026**, compiled to WebAssembly, and the **real Biber**. Changed is this: XeTeX reads no PDF as a picture, a small stand-in finds the fonts in place of fontconfig, ICU carries a smaller set of data, and paper sizes are fixed. They run in a worker of the surface. The server never typesets.

![Pages set by the chosen engine: article with pdfLaTeX and XeLaTeX, TikZ, slides, thesis](latex/engine.png)

### Numbers

Both engines ran in Node 22 on the same machine (4 cores, 2.1 GHz), one after the other. Times are single runs, not averages. The browser is measured above. "Second" is after adding a line to the finished document. Both had their files on the disk, so loading over a network is not in the times.

| Document | | TeX Live programs, pdfLaTeX | TeX Live programs, XeLaTeX | Tectonic 0.1.7 (`glyphtex-engine`) |
|---|---|---|---|---|
| Article, 2 pages, Biber | first | 3.4 s | 3.5 s | 3.6 s, with errors: no Biber, no German |
| | second | 0.6 s | 0.8 s | 1.1 s |
| Slides, 8 pages, beamer | first | 2.1 s | 2.3 s | 2.6 s |
| | second | 1.8 s, next one 1.1 s | 2.5 s | 2.6 s |
| Drawings, TikZ and pgfplots | first | 5.8 s | not run | fails: `standalone.cls` missing |
| | second | 5.5 s, next one 2.6 s | not run | – |
| Thesis, 118 pages, 10 pictures, Biber | first | 10.3 s | 11.5 s | 9.7 s, with BibTeX in place of Biber |
| | second | **2.1 s** | 3.9 s | 4.7 s |

The Tectonic documents had `backend=biber` changed to `backend=bibtex`; otherwise it would not set them.

| | TeX Live programs | Tectonic |
|---|---|---|
| Size of all | 48.2 MB | 13.3 MB with its extra packs |
| Loaded for one document | 4.0–7.8 MB packages and fonts, 2.2 MB format (XeLaTeX 5.1 MB), program 0.5 MB (XeLaTeX 1.3 MB), Biber about 4.5 MB when used | 13.3 MB |
| Packages | 3,165 of TeX Live with files, 15,799 files | the author's selection; `standalone` and German were missing |
| Fonts | Latin Modern, TeX Gyre, Libertine, NewTX, NewPX, Font Awesome 5, the classic PostScript fonts | the author's selection |
| Bibliography | BibTeX and Biber | BibTeX |
| SyncTeX | yes, both programs | yes |
| Programs | pdfLaTeX (the default of Overleaf), XeLaTeX | XeLaTeX only |
| Without internet | yes, all from the own server | yes |
| Licence | pdfTeX GPL-2+, XeTeX MIT-like, xdvipdfmx and BibTeX8 GPL, MakeIndex own free licence, Biber Artistic-2/GPL; packages mostly LPPL | MIT |

Looked at and not tried: **SwiftLaTeX** (AGPL, last change June 2024, old TeX Live, no Biber) and **busytex** of TeXlyre (AGPL, works, but its data comes in blocks of 90 to 400 MB). The recipe for Biber is theirs. **LuaLaTeX** is left out for now; documents that need it get a plain message.

### Why in the browser and not on the server

- A component on the server has a limit on memory and time and serves everybody at once; a thesis needs seconds of a whole core. That is the queue people know from Overleaf. In the browser everybody has their own core: no queue, no time limit that belongs to somebody else.
- A document is a program from a stranger. In a worker inside the sandboxed surface it sees a file system in memory with its own project and the packages, nothing else. There is no network and no shell in the program. Time is limited by ending the worker, memory by 2 GB of WebAssembly, output by the same.
- The other side: an old phone is slower. Reading there uses the last finished PDF and needs no typesetting.

### Parts left out on purpose

Fonts and packages above a size are left out (the build writes the list, `packages.json`). The large `cm-super` fonts are replaced by Latin Modern in the font map, as the shapes are the same design.

## Design on one page

**Data.** Project, entries (folder, text, file), versions, remarks (comments and suggested changes), tags and stars per person. Rights are the platform's: view, comment, edit, owner.

**Writing together.** One live room per project, its state is all texts. The editor is CodeMirror 6; its own operational transformation maps onto the platform's rooms (send after a version, others first, send again). After a pause the room is stored, the server reads it and writes the texts, moves the marks of comments and keeps a version after a break in the work.

**Typesetting.** The worker holds TeX Live as a read-only file system. Packages lie in 193 small parts and are fetched when a file is first opened, then kept by the browser. The worker reruns as `latexmk` does, until nothing changes. The auxiliary files stay, so the second run is one pass. The last good PDF stays visible when a run fails.

**Screen.** One top bar with name, people, share and set. Files and outline left, text in the middle, page right. On a phone one of them at a time.

**Server.** Rust as every app, about 2000 lines, no typesetting.

## Needs from the core

- **What one request may compute belongs in the guide.** A request ends with "budget exhausted: fuel" and the person sees 502. Nothing in the guide names the budget, and the local tests do not stop at it. Measured for one whole request: SHA-1 of 18 MB, base64 of 31 MB. Smallest form: the number in the guide, a way to ask what is left, and the same limit in the tests.
- **The limit of one call in the tests.** The guide says 1 MiB, the stand-ins take 32 MiB for the body of `fetch`. Smallest form: the stand-ins refuse what the real one refuses.
- **Personal keys without a declared name.** `secrets::set_mine` with a name for each server works in a.cloud, but `check` wants a line under `[secrets]`, and the stand-ins refuse the names. I have a line `own_keys` that an administrator has to leave empty. Smallest form: `[secrets] personal = true`.
- **A word when rights in Files change.** What: an event, or a new asking of the page, when a given file is shared with somebody, no longer shared, or taken back out of the bin. Why: a removed file arrives at once, sharing and taking back did not when I tried (no longer sharing I did not try); a linked picture shows up only on loading again. Smallest form: `FILE_CHANGED` for these too. Meanwhile the app asks again when the person comes back to its tab or presses the file.
- **The limits of a room belong in the guide.** What: `send` takes about 64 KiB for one batch and answers more with 422, a state holds 8 MiB. Neither stands in the guide, and the refusal reaches the app only as the words "Request failed with status 422", which it must read out of a sentence. Why: this app sent the same batch for ever and said "No connection"; Office cuts below a limit it found by itself. Smallest form: both numbers in the guide, and an outcome `refused` beside `stored`, `behind` and `full`.

- **A cache for the assets of a surface.** What: files from `surface/assets/` are loaded once for each version, not at each visit. Why: the frame has no origin, and Chromium keeps nothing for such frames, although the answers say `immutable`. It concerns every app with an engine, so I expect Office as well; I did not measure it. Smallest form: the page around the surface fetches them and hands them in, or the kit does with `surface.store` what this app does now (`surface/tex/pantry.ts`).
- **`surface.store` fails for large values.** In Chromium with a profile on disk, `get` of a value of 1 MiB answers `unavailable` ("Failed to read the 'result' property from 'IDBRequest': The request has not finished"), each time, though the guide allows 1 MiB. In a private window it works, so a test there does not show it. Smallest form: take each result in the `success` of its own request, not at the end of the transaction. Parts of 60,000 bytes work, and I keep to them until then; where between the two it begins I did not look for.
- **Large data beside an app.** What: files of an app that are delivered apart from its package and can be added later by an administrator (for example more fonts, LuaLaTeX, languages). Why: the package limit of 64 MiB is nearly used up. Smallest form: a second package of the kind "data" which adds assets under a folder of an app.

## Needs from the kit

- **A field for a key.** `TextField` of a page cannot hide what is typed; in a surface there is `password(label)`. Where: the keys for repositories and Zotero, Mail too. Smallest form: `kind="password"`.
- **Quiet saving of a live state.** When two pages send a snapshot at the same time, one gets 409, which is right, but the browser writes it into the console as an error. Smallest form: 200 with `behind`. Likewise the warning "Unrecognized Content-Security-Policy directive 'webrtc'" on each page.
- **Menus of a surface on the phone.** The entries of `surface.menu` stand 32 px apart at 390 px, too close for a finger. Smallest form: 44 px in the narrow form, as in the menu of the bar. See `latex/elsewhere.webp`, right.
- **A link in a menu, and a window of its own.** What: an entry of `Menu` and `FileBar` with `to`, and a way to say that it opens in a new window; or `surface.open` for a path of the plugin. Why: the pages alone are meant for a second screen, but only a link in a dialog can be opened there, with Ctrl held. Smallest form: `to` and `apart: true` on an entry.
- **One tab alone.** The readable view has one group of tools, "Write", and the ribbon draws a row with one tab for it. Smallest form: no row of tabs when there is only one.
- **Ribbon on the phone.** The names of the groups ("Insert", "Point to") stand directly under the names of the tools and read as one text. Smallest form: a little space between, or no group names in the narrow form. See `latex/rich-phone.webp`.
- `build.sh` has a fixed list of apps and a function that builds the engine of an app. It needs `latex` in both.
