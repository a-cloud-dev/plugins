# Forms: the order

Read `agents/new-app.md` first. Folder `plugins/forms`, branch `app/forms`, working name "Forms" / "Formulare" (in one place). Measured against **Google Forms**, with what people miss there from Microsoft Forms and Typeform. Examples to read: `plugins/wiki` (editing, rights), `plugins/projects` (its forms, lists), `plugins/calendar`.

1. **Make a form as easily as in Google Forms:** a list of cards, the chosen one is edited in place, saved by itself. Questions: short and long text, one choice, several, drop-down, scale, stars, grid (one or several per row), date, time, number, address, file. Texts, pictures, sections as pages. Required, hints, checks (number between, length, pattern in plain words), "Other", mixed order. Move by dragging and by keys, copy, undo. Look: colour and picture on top. Preview. Templates (feedback, registration, order, request, quiz).
2. **Answer it:** one page or by sections, with progress; a draft survives a reload; confirmation text; change one's answer if allowed; one answer per person if wanted; open from/until, closed after N answers. Whether names are recorded is said clearly at the top; "without names" is really without names, also for the maker, administrators and in the audit as far as the app decides it. Very good on the phone.
3. **Answers:** live summary with charts (from the kit), by question, one by one; filter; export to Excel and CSV into Files, and a table that stays up to date if it can be done well; files of answers go into one folder in Files of the maker; delete answers; notice at a new answer (each, or once a day).
4. **Branches and more:** go to a section by the answer; show a question only if; quiz with points, right answers and feedback; answers taken over into later texts; values filled in by the link; limits per choice ("20 places", never oversold when two press at once).
5. **Together:** several people edit with the rights of the platform (view, edit, see answers apart); share by link inside the cloud, with people and groups; reminder to those who have not answered (only if names are recorded).
6. **Requests with approval:** a form can have a next step: named people say yes, no or ask back; the asker sees the state. Keep it small.
7. **For the suite:** results in the search of the cloud; assistants may read forms and summaries only as the person may, and never answer for somebody.

**People without an account:** wanted most by everybody, and the platform has no public pages yet. Do not build a way around it. Write in your status what a public form needs (address, limits, protection against machines without an outside service, files, data protection, language), and keep "who answers" as one part so that it comes in later without other changes.
Step 1 to 3 are done when a registration with 12 questions is made in a few minutes, answered by 200 made-up people, read as a summary and opened as a table, on 1440 and 390 px.

## 2026-12-30, noon: the design is accepted (0f3f3cf3)

- **Without names:** with few answers the day, the order, the number of an answer or a file can still give a person away. Numbers of such answers must not follow the order of arrival, names of uploaded files and who uploaded them must not be kept, the table in Files is written in a mixed order, and "3 of 5 have answered" beside a list of names is shown only from five answers on. A test for each. Reminders go to those who have not answered without telling the maker who that is.
- **Results as a table that stays up to date:** a cell beginning with `=`, `+`, `-` or `@` must stay text in Excel and CSV.
- **Changing a form that already has answers:** a question that is gone or changes its kind keeps its old answers, and the maker is told before.
- **People without an account** come with the public pages of the core; `src/visitor.rs` is the right place. Build nothing of your own for it.
- **Limits per choice and "closed after N":** counted in the same transaction as the answer; a test with two answers at the same moment.

- **2026-12-30:** the sign of the app is drawn, `agents/icons/forms.svg`, rule in `agents/COMMON.md`.

## Reading of 2509a3ab (30 December): not fit yet

Good: formulas in exports, foreign text, places per choice with many at once, tools, licences. First come 1 to 7, each with a test that failed before (paths under `plugins/forms/`):
1. **A file in an answer without names keeps its real name** (`src/sending.rs:219`, `src/results/mod.rs:201`, `src/replies.rs:140`): a.cloud serves a kept upload under the name of the upload. Copy the content into a new blob with the plain name, keep only that one. Look for a name inside the file too (properties of a document, a picture's camera data): say in the app that these stay.
2. **A removed choice or grid row empties old answers** (`src/change.rs:75`, `src/answer/flow.rs:100`): read what was retired wherever answers are shown, counted and exported.
3. **An approval counts for text nobody saw** (`src/sending.rs:314`, `src/approval.rs:207`, `page/screens/Reply.tsx:46`): the decision carries the state it was made on and is refused if that changed; `send` locks the row first.
4. **Somebody taken off the approvers still reads and decides** (`src/approval.rs:57-88, 214`, `src/replies.rs:54`): take their open decisions away and look at those requests again.
5. **About 50 files of the same name stop the table and the copies** (`src/results/keeping.rs:89-98, 207`): a unique name for each; one failed file never stops the table. Test: 60 answers.
6. **"Send" does nothing and says nothing** when a choice filled up or a question was added meanwhile (`src/sending.rs:128-150`, `page/ask/Filling.tsx:71`, `page/screens/Fill.tsx:90`): a message always, jump to the page, load the questions again.
7. **Who answered can still be worked out**: the key of a file counts upwards (`src/results/mod.rs:120, 200`), use a random one. And the live view: without names, show, count and export answers only from five on, and add new ones in groups of five; until then "N answers, shown from five on". What cannot be hidden is said to the person before answering.
8. Changing one's own answer deletes what one said to questions removed since (`src/sending.rs:253-268, 299`).
9. Reminders leave out groups the maker is not in, without a word (`src/reminding.rs:43`): say which, and no count that leaves them out. `Denied` is not "empty".
10. Approval on, but nobody can decide (`src/approval.rs:116`, `src/leaving.rs:79-91`): accept no requests and say so to the maker; nobody ever decides their own.

**Soon after:** `src/views.rs:225` tells people the exact places left, and team members without the right to see answers can read counts through places; `src/leaving.rs:25` must hear `thing.deleted` and `thing.handed-over` (a.cloud 0.8.4); title and introduction saved one by one; pictures no longer used are freed; requests turned down give their place back.

Your decisions in the status are fine. `.github` lists are the lead's. Then name the new commit in "Ready for a first release".

## Reading of 8835c49e (30 December): fit, two things before the version

All ten points are cured, well done. Before it goes into the store:
1. **Taking an approver off can say yes by itself** (`src/approval.rs:154`): A and B must agree, A has, the maker removes B to name C, and the request is agreed at once. If the one who goes had not agreed, the request stays waiting; without anybody left it goes to the owner, never to the person who asked. The same when somebody leaves the company. Test: A agrees, B is removed, still waiting; C is named and is asked.
2. **Say before what "without names" costs the maker** (`page/texts/*/settings.ts`, `rules.names.off`): "Answers are shown in groups of five, also after closing. With fewer than five answers you see none." On a closed form: "3 answers are not shown, so that nobody can be recognised." That stays so: closing must not reveal the rest, since one could close and open after each answer.

With them, if quick: deleting left-over results also deletes who took part (`src/leaving.rs:142`, `src/forms.rs:107`); a new owner of a form without an approver gets a notice. Then name the new commit in the status under "Ready for a first release".

## Second version (2 January)

Your first version is in the store and all cures of the last reading are in `main`. First bring `app/forms` up to date: merge `origin/main`, take the `main` side for `.github`, `release-please-config.json` and `sdk.commit`, drop nothing of your own folder. Stay on the SDK that `sdk.commit` names; what a.cloud 0.8.5 brings comes later with its own note. From now on a migration is only added, never edited: 0.1.0 is installed by people. Every new migration is tested on a database of 0.1.0 with rows in it.

In this order, each point with a test that failed before, pushed when done:
1. Pictures for the store in English AND German: the English ones are missing, and the website shows German pictures to English readers. Made from the running app with made-up names.
2. **The table in Files**: when answers are opened it is brought up to date; do the same by a job after new answers, as far as a job may write the file. If it may not, say exactly which call refuses, and leave it.
3. Branching that a maker can check: a view of all ways through the form, and a warning for questions nobody can reach.
4. Templates for what small companies ask most: leave, sick note, order, feedback, registration, survey. Each in both languages.
5. A file answer can be seen in the list of answers without downloading it.
Not now: forms for people without an account (the core has to offer public pages first).

When the points are done: news for people at the top of `listing.toml` (`version = "next"`, English and German, plain words), the whole `./build.sh test forms` once on the last commit, and "Ready for the second version: <commit>" in the status with what was not checked. The lead reads it, and the owner decides about the store.
