# Forms: status

Branch `app/forms`, folder `plugins/forms`. Order: `agents/forms.md` on `lead/briefs`.

## State

All seven steps of the order are built and can be read and tested. The rest is named under "Left open" and "Not checked".

## What people do most, in order

My judgement, not a statistic.

1. Fill in a form somebody sent them, often on a phone.
2. Make a form: type questions, choose the kind, look at it, send it.
3. Look at the answers as a summary.
4. Take the answers out as a table.
5. Close it, or let it close by itself on a day or when it is full.
6. Read or delete a single answer.
7. (Fewer) Branches, quiz, limits per choice.
8. (Fewer) Work on a form with others, remind people, say yes or no to a request.

## Table of functions

Measured against the public help pages of Google Forms, read on 30 December 2026 (support.google.com/docs/answer 7322334, 3378864, 141062, 7032287, 2839588, 139706, 2917686, 145737, 2839737), with Microsoft Forms (support pages on branching, settings, limits, file questions, languages, templates) and Typeform (its developer pages; its help pages could not be read). Most needed first.

| Function there | Here |
| --- | --- |
| Short and long text, one choice, several, drop-down, scale, stars, two grids, date, time, file | step 1 |
| Number and postal address as kinds of their own | step 1 (Google has them only as a check on text, or not at all) |
| Required, explanation, "Other", mixed order of choices | step 1 |
| Copy, move, undo, saved by itself | step 1 |
| Texts, pictures, sections as pages | step 1 |
| Video as a block | left out: it would load from outside |
| Checks with own words | step 1, as plain choices and not as patterns to program |
| Colour and picture on top | step 1 |
| Fonts | left out: the suite has one look |
| Preview, templates | step 1 |
| Publish, close, words when closed, day to open and close, close after N answers | step 2 |
| Progress, confirmation words, change an answer, one answer per person | step 2 |
| Draft that is kept | step 2 |
| Names recorded or not | step 2 |
| Summary, by question, one by one, delete | step 3 |
| Excel and CSV, table that stays up to date | step 3 |
| Notice at each new answer | step 3, or once a day |
| Files of answers in a folder of the maker | step 3 |
| Section by answer | step 4 |
| Show one question only if (Typeform; the most missed in Google Forms) | step 4 |
| Quiz with points, right answers, feedback | step 4 |
| Answers in later texts (Typeform) | step 4 |
| Values filled in by the link | step 4 |
| Limit per choice (an add-on at Google) | step 4 |
| Several makers | step 5, with seeing answers as a right of its own |
| People and groups who may answer | step 5 |
| Reminder (Microsoft) | step 5 |
| Yes or no to an answer (an add-on at Google) | step 6 |
| Questions taken from another form | later; copying a whole form is there |
| One form in several languages (Microsoft) | later |
| Order things by rank, recommend 0 to 10 (Microsoft) | later; a scale from 0 to 10 covers the second |
| Time limit for a quiz (Microsoft) | later |
| Summary for those who answered | later |
| Signature, payment | left out |
| Answers from people without an account | needs the core, see the end |

## Design on one page

**A form is one list.** Questions, texts, pictures and sections stand in one list, `paper`; a section begins a new page. So one way to move, copy and undo serves everything.

**A change names only what it touches.** The page sends the questions that changed, the new order and what is gone; the server puts that into the newest state. Two people who work on two questions do not overwrite each other, and undo is the same change the other way round.

**What page comes next is decided once.** `src/flow.rs` decides on the server which questions were really asked. `page/flow.ts` does the same in the browser. Both run the same cases in `tests/flow.json`.

| Table | Holds |
| --- | --- |
| `form` | title, `paper`, `rules` (all settings), look, state, where files and the table go |
| `answer` | one answer: who (or nobody), when, all values, points, state of the request |
| `given` | the same values one by one, for counting and filtering |
| `answer_file` | a file of an answer, first kept by the app, then in the folder of the maker |
| `started` | a draft of an answer, only for forms with names |
| `crowd` | who has answered a form without names, if one answer per person is wanted |
| `told`, `watch`, `place` | who was invited, who wants notices, the last folder of a person |
| `word` | what was said about a request |

**Rights.** Three things of the platform with the same number, so each is given alone:

| Thing | Means |
| --- | --- |
| `form` (view, edit, share) | the team that makes it |
| `results` (view, share) | who may see answers |
| `sheet` (fill, share) | who may answer |

Whoever has none gets "not found". Whoever may only answer learns nothing about places left behind a limit except "full", and never the right answers of a quiz before sending.

**"Without names" is without names.** Such an answer holds no person and only the day, not the time. Answers come into sight five at a time (`src/hiding.rs`), files are copied under a plain name, and their addresses are drawn by lot. If one answer per person is wanted, `crowd` holds the people as sorted lists that say nothing of when or which answer. Drafts of such a form stay on the device. Notices go out without a name. This is said at the top of the form in one sentence. **What the app does not decide:** the log of the server and the write log of the database could tell who sent something at what moment.

**Who answers is one part.** `src/visitor.rs` alone says who is answering and whether they may. A person without an account becomes a third kind there.

**Screens.** Start: "My forms" and "To fill in". A form: Questions, Answers, Settings as tabs. The form as others see it is a page of its own.

## Wish of 30 December: a page of its own, a brand, inside and outside

The person who ordered the app asks for three things. They are part of the plan from now on.

| What | Where it comes | How |
|---|---|---|
| The form looks like a web page of its own | step 2 | the page for answering has no side list: picture on top, logo, colour, words of welcome, page of thanks |
| Make it beautiful | done | eight ready pictures drawn for this app, one press puts one on the form, undo takes it back; own picture, logo and colour |
| A brand for everybody | done | a brand is a thing of its own: name, logo, colour, picture, closing line. It is shared with platform rights, can be the standard for new forms, and a change reaches every form that uses it |
| Forms inside and outside | step 2 inside, outside with the public pages of the core | "who answers" is one choice, kept in `src/visitor.rs`. Nothing for outside is shown before it works |

**Needs from the core for this**

- Public pages: an address without signing in, for one form at a time, that can be switched off at once. A public form further needs limits per address and per form, protection against machines without an outside service, limits for files of people without an account, a notice on data protection with the name of who is responsible, and the language of the browser. `pages::visitor()` is already the right way to tell visits apart.
- A page without the top bar of the cloud, for people who only answer.
- Files written by a job on behalf of the person who gave the folder. Why: the results table should change at the moment of an answer, and the one who answers has no right to that folder. Smallest form: a job may replace one file its person has connected. Also for: calendar, mail, projects.
- Colour field of the kit: only ten fixed colours, a house has its own. Where: the colour of a brand, typed as #1f8a8a until then. Also for: slides, calendar.
- The brand of the cloud (name, logo, colour) in one place. Smallest form: apps may read it. Other apps that would use it: slides, documents, mail. Until then the brand lives in this app.

**Needs from the kit for this**

- What: a page background and a choice of a few typefaces. Where: page for answering. Other app: wiki, for its public front pages.

**Proposal where nothing was decided:** everybody may make a brand and share it; only administrators make one the standard for the whole cloud.

- What: the list "one choice" as round buttons, a grid question, and stars or a scale to press. Where: page for answering, built from lists and choices until then. Other app: contacts, projects (surveys in a meeting).
- What: buttons, fields and rows of at least 44 px on a phone. Where: every page at 390 px, measured heights are 28 to 36 px. If a larger area takes the finger already, this falls away. Other app: all.

**Two more needs from the core**

- Pictures on tiles without a drawing area. `{ kind: 'picture', asset }` in a list needs files in `surface/assets/`, but they are only packed when the app also has a surface script; without one the picture answers 404. Smallest form: pack `surface/assets/` whenever it is there. Also for: every app with templates. Until then the designs and templates show a coloured sign.
- An entry in the search that one of two things opens. A form has an entry for its makers and one for those who fill it in, so a maker finds an open form twice.

## Ready for a first release

Branch `app/forms`, commit `b700bf7e` (`fix(forms): what the reading of 2509a3ab found`), the last one that touches `plugins/forms`. The newest `main` is merged in. I made no branch `app/forms-ready`, because my order allows me to push to this branch only and nothing in it is half done.

- In: all seven steps below. Not in: people without an account. Known limits: `plugins/forms/docs/limits.md`.
- Needs a.cloud 0.8.4; tried with it. `sdk.commit` is raised to the one you named (a commit of its own, `chore: the SDK that belongs to a.cloud 0.8.4`). I ran only the tests of Forms with it, not those of the other apps.
- Fields of people: none.
- Not tested: see "Not checked".

## Answer to the reading of 2509a3ab

Points 1 to 10 and "soon after" are done, in commit `b700bf7e`. One commit, because the points meet in the same files. Each has a test that I ran against the state before (`050c2661`) and saw fail: `tests/reading.rs`, `tests/nameless.rs`, `tests/suited.rs`, `page/returned.test.ts`. `page/reply.test.ts` (the page of point 3) is new too, but I did not run that one on the old state.

| Point | Now |
| --- | --- |
| 1 Names of files | without names the content is copied into a new file `1.pdf`, only that is kept (`src/attached.rs`). The form says that names inside a file stay |
| 2 Choices and rows removed | their words are kept and used in the list, the summary and the files (`Retired::whole`) |
| 3 Decision on what was read | every change and every reply raises a number; a decision with an older one is refused and the page shows the newer state. The form is locked first, then the answer |
| 4 Taken off the approvers | open decisions go, the request is looked at again: the others go on, else the owner, never the person who asks |
| 5 Files of the same name | each name has a part of its own; a file that fails is counted, shown and can be tried again |
| 6 "Send" that says nothing | always a message, the page jumps to the question, questions are loaded again, what was written stays |
| 7 Who answered | keys of files by lot; answers without names are shown, counted and saved in groups of five; the form says what cannot be hidden |
| 8 Changing one's own answer | what was said to removed questions, choices and rows stays |
| 9 Reminders | groups the maker cannot read are named, and then there is no count |
| 10 Nobody can decide | the form takes no request and says so to both sides; the owner gets a notice when the last one leaves the cloud; nobody decides their own |
| Soon after | only "full", never a number, and nothing for team members without the right to see answers; `thing.deleted` and `thing.handed-over` heard; title, introduction and look saved one by one; pictures nobody uses go after a day; a request turned down gives its place back |

**Decided by me, please look:** the groups of five stay strict after a form is closed. With 13 answers three stay unseen, and the page says so. Showing the rest at closing would let a maker close and open again to see single answers. Proposal: leave it.

## State on 30 December, night

| Step | State |
| --- | --- |
| 1 Make a form | done: 16 kinds of parts, checks, moving, copying, undo and redo, saving by itself, five templates and the empty form, eight designs, preview, a word to the maker when there are answers already. README, sources, page in the store. The commit that names the app is `63f54c55` |
| 2 Answer it | done: page of its own, progress, draft, names or not, one answer each, open from and until, closed after N, change one's own answer while the form is open, page "For me" with forms to fill in, requests to decide and own answers |
| 3 Answers | done: charts, one by one, filter, delete, Excel and CSV, table in Files, files beside it, notices |
| 4 Branches and more | done: sections by answer, show only if, answers in later texts, places per choice, quiz with points, right answers, words for right and wrong, points by hand, values from the link (the preview makes such a link) |
| 5 Together | done: rights to view, edit and see answers apart, people and groups, reminder once a day, "x of y have answered" |
| 6 Approval | done: up to ten named people, all must agree, one no ends it, asking back and replying, the asker sees state and course |
| 7 Suite | done: forms in the search, four tools for assistants that only read, handing over when a person leaves |

**Without names, each with a test:** no person and no time at an answer, order mixed, file names and senders not kept, table in mixed order, "x of y" only from five answers on and only with one answer each, no reminder, notice once a day from five new answers on. The maker is told how many were reminded, never who.

### Decided by me, please look

- Nobody ever decides on their own request.
- If somebody who decides leaves or is taken off, the others go on; if nobody is left, the owner of the form decides on what is open, unless it is the owner's own request: that waits until somebody is named.
- Changing an answer clears points given by hand and starts the approval again. A decided answer cannot be changed.
- Without names nobody can change an answer: finding it again would need a trace of the person.
- Forms of a person who leaves go to whom the administrator chose. With a team folder chosen, forms and brands wait for the administrators under their name. With nobody chosen, what others have stays, its unshared parts (answers, approval) wait for the administrators, and what nobody else has goes. Before this, the answers of a form that others only filled in would have been lost.
- "Begin with this answer" stands at an answer for those who read or decide it: it gives title, text, the way back and, with names, the person.
- `.github/release.py` and `.github/workflows/plugins.yml` also list the apps. They are outside my folders, so I left them: Forms is missing there.

### Left open

- Forms for people without an account: wait for the public pages of the core. `src/visitor.rs` is the one place.
- The table in Files is brought up to date when somebody opens the answers, not at the moment of an answer (needs the core, above). What is saved or loaded by hand follows the filter; the table that stays up to date always holds all answers.
- One file holds about 5,000 answers to 12 questions. A request may only compute so much; 7,000 still went through, 8,000 did not. The app says so before it begins.
- The list "For me" shows the newest 100 of each kind.
- Logs of the server outside this app may still show who called the address of a form without names. The app cannot change that.

### Checked

- `./build.sh test forms` from beginning to end, without a fault: 84 tests of the server on real PostgreSQL, four answers at the same moment for one place among them, 87 tests of the page, Clippy, `acloud-plugin check`. The package is 1.0 MB.
- In a running a.cloud: a registration with 12 questions, 200 made-up answers sent eight at a time (about 4 seconds for all, on the machine of this session), read as a summary and one by one.
- Looked at: start, editor, filling in, answers, one by one, settings, "For me" at 1440 px light in German and dark in English, at 390 px light in English and dark in German. Nothing wider than the screen.
- With 20,000 made-up answers in the running a.cloud: summary 2.2 s, filtered summary 0.7 s, list 0.1 s. Two or three queries for the summary, whatever the number. Before this check, summary and filter broke off above about 10,000 and files above about 5,000; now the database adds up. Files with 5,000 answers: 0.8 s.
- After the reading, in a.cloud 0.8.4 at 390 px in German: a form without names with a file of 100 MB (sent in under a second on this machine), a choice that filled up and a question added while somebody was writing, 2 and then 6 answers. The warning "nobody can decide" at 1440 and 390 px, dark, both languages. Two accounts once more.
- Places per choice cost one query, whatever the number of choices.
- Two accounts in the browser: a reminder, a request sent on 390 px, asking back, replying, agreeing. The second person gets "not found" for the editor, the answers and forms not meant for them.
- A brand with a logo from Files at 390 px, dark, German.
- With the keyboard alone: a new form, its name, two questions with choices, deleting one, opening it, filling in, sending.
- A question without choices no longer lets a form open, and never blocks sending.
- By hand: moving a question with the mouse and loading again, a design, quiz with points, filling in by a link, changing one's own answer.

### Not checked

- The notice of files that could not be copied and of groups that cannot be read, seen in the browser: only the answers of the server are tested.
- A screen reader. Moving questions, settings and approval with the keyboard alone.
- Real phones; 390 px is a browser window with touch.
- More than two people at the same time in the browser.
- "Begin with this answer" with another app: none in this repository takes anything yet. A test of the page checks what is given.
- More than 20,000 answers. Many people sending at once beyond eight.
- How long a person needs to make the form with 12 questions; mine was made by a script.
- Assistants with a real assistant; the tools are called by tests.

### Pictures, made-up content

![Editor, German, light, 1440](../../plugins/forms/assets/make.webp)
![Form, English, dark, 1440](../../plugins/forms/assets/fill.webp)
![Answers, English, dark, 1440](../../plugins/forms/assets/answers.webp)
![Start, German, light, 1440](../../plugins/forms/assets/start.webp)
![Four pages at 390, both languages, light and dark](../../plugins/forms/assets/phone.webp)
![A choice that filled up, answers in groups of five, nobody can decide; 390](../../plugins/forms/assets/careful.webp)
