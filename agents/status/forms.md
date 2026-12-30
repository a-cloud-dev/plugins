# Forms: status

Branch `app/forms`, folder `plugins/forms`. Order: `agents/forms.md` on `lead/briefs`.

## State

Design written, building step 1.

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

**"Without names" is without names.** Such an answer holds no person and only the day, not the time. If one answer per person is wanted, `crowd` holds the people as sorted lists that say nothing of when or which answer. Drafts of such a form stay on the device. Notices go out without a name. This is said at the top of the form in one sentence. **What the app does not decide:** the log of the server and the write log of the database could tell who sent something at what moment.

**Who answers is one part.** `src/visitor.rs` alone says who is answering and whether they may. A person without an account becomes a third kind there.

**Screens.** Start: "My forms" and "To fill in". A form: Questions, Answers, Settings as tabs. The form as others see it is a page of its own.

## Wish of 30 December: a page of its own, a brand, inside and outside

The person who ordered the app asks for three things. They are part of the plan from now on.

| What | Where it comes | How |
|---|---|---|
| The form looks like a web page of its own | step 2 | the page for answering has no side list: picture on top, logo, colour, words of welcome, page of thanks |
| Make it beautiful | step 1 | ready designs to choose from, each a colour and a layout, seen in the preview at once |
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

## State on 30 December, evening

| Step | State |
|---|---|
| 1 Make a form | all 16 kinds of parts, checks, moving, copying, undo and redo, saving by itself, six templates, colour, picture and logo on top, preview. Missing: README, listing, pictures, the commit that registers the app |
| 2 Answer it | a page of its own with picture and logo, progress, draft, sending, page of thanks, names or no names, one answer each, open from and until, closed after N, places per choice, files, link, people and groups. Missing: changing one's own answer, the list "To fill in" |
| 3 Answers | done but for two points: live summary with charts, one by one, filter by an answer, delete one, Excel and CSV as a download or into a folder of Files (the place is remembered), a table in Files that stays the same file, files people sent beside it, notices each time or once a day. Missing: the filter does not reach the saved table; the table is brought up to date when the answers are opened, not at the moment of the answer (needs the core, below) |
| 4 to 7, brands | branches, conditions, texts from earlier answers and places work already. Quiz marks, values from the link, reminders, approval, search and assistants are not begun |
| Brands | a page of their own: name, logo, colour, picture, last line. Shared with people, groups or everybody. An administrator can make one the start of all new forms. A change reaches every form that uses it. What a form sets itself wins over the brand. Missing: ready designs, picture taken from Files |

Checked: 40 tests of the server on real PostgreSQL, four answers at the same moment for one place among them, 78 tests of the page, looked at in a running a.cloud at 1440 px light and 390 px light and dark, in English. A registration with 12 questions and 200 made-up answers is added up and exported in a test, and LibreOffice reads the Excel file with all 200 rows. The summary reads every answer in steps of 200, up to 20,000. **Not checked:** the time this takes with many answers, German on the screen, dragging with the mouse, a screen reader, the full `./build.sh test forms`.

Found and mended: opening, closing and the rules in the settings were saved but answered in a way the page took for an error. The tests of the server now ask for the right answer.
