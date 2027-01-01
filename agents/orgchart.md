# Org chart: the order

Read `agents/new-app.md` first. Folder `plugins/orgchart`, branch `app/orgchart`, working name "Org chart" / "Organigramm" (in one place). Examples to read: `plugins/contacts`, `plugins/projects`. Measured against the org charts of Microsoft Teams/Delve, Personio and Pingboard. A SMALL app: good and quick rather than large.

What it is for: everybody in a company sees who does what, in which department, and who leads whom. The cloud knows only names, addresses and groups of people; title, department and lead are kept by this app.

1. **See it:** a tree from the top or around one person; open and close branches, zoom, move with mouse, touch and keys; quick with 5,000 people (only what is in sight is drawn). A person's card: picture, title, department, place, lead, team, address, phone if given. Search by name, title, department. On the phone a list to walk up and down through, not a shrunken drawing. Second view: departments; third: a plain list to sort and filter. A screen reader gets a real tree.
2. **Keep it:** people of the cloud are chosen, people without an account may be added too; title, department, place, lead, second lead (dotted line), deputy, start day; open positions and who fills them; several people in one position. Drag to another lead, with undo; circles are impossible. A change can carry a day ("from 1 March") and shows up by itself then. History: who changed what.
3. **Who may:** everybody in the company sees it at first, an administrator can narrow this; a few named people edit, or the lead of a department only their part. Every person may correct their own phone and place if this is allowed. Fields can be shown only to editors. No birthdays, pay or private data: it is not a personnel file.
4. **In and out:** import from CSV and Excel with a preview and what will change, matched by address, repeatable; export as CSV, picture and PDF (A4/A3, over several pages if needed), saved into Files at a place that is remembered. Printing.
5. **For the suite:** other apps can ask "title, department, lead, deputy and team of this person" through the platform's calls between apps, with the rights of whoever looks (Contacts, Chat, later requests for leave). Results in the search of the cloud. Tools for assistants, read only: who leads X, who is in department Y.

Keep in mind: a person whose account is gone leaves an open position; their team does not vanish. Several companies or trees in one cloud are possible.
Step 1 and 2 are done when a company of 60 made-up people is imported, changed by dragging and found by title, on 1440 and 390 px, and 5,000 people stay quick (say how you measured).

## Title and department belong to this app (changed by the owner on 30 December)

This replaces the older text "belong to the profile". Fields of people come from the app that needs them; see "Fields of people" in `COMMON.md`. This app keeps title and department in its own table (`src/profile.rs`), behind one part, and does not use `profiles` or `directory.positions`. When a.cloud has the general interface, the app declares both as its fields, and a.cloud shows them everywhere while the app is installed.

**Before the first release (reading of bbf28d9c):**
1. `src/planned.rs:181-200`: a former editor sees current values in an old waiting change.
2. `page/screens/Exchange.tsx:16`: do not offer .xls and .ods.
3. `src/import/read.rs:19,172`: the app reads back its own list of 5,000 people, or says before that csv is needed.
4. `src/import/known.rs:67,91`: an account added by hand is doubled by an import: say it in the preview, offer to join them.
5. `src/profile.rs:60-84`: `move_over` has no caller and no test: remove it, correct the status.

## 2026-12-30, noon: the design is accepted (c841f70b)

- **Who is an administrator:** no app is told yet. Use the way of Mail (`plugins/mail` on main, the one function around `directory::members`), in ONE function, checked by every route on the server.
- **"Visible to everyone" means people of the cloud, not guests.** Guests see a chart only when it is shared with them. A test with a guest.
- **One position per person:** keep it, but say it in words when an import or a dragging would give somebody a second one, and offer "second lead" there.
- **Undo** must never overwrite what somebody else changed since: then say so and offer the newest state.
- **Pictures of people** are noted for the core. Initials until then.
- "Forms", "Whiteboard" and you are built at the same time. A missing part of the kit goes into your status file, not into the app.
- **Coming later, leave room for it (the owner's wish):** departments, teams of a lead, positions and roles ("First aid", "May order") shall be usable as groups for rights in the whole cloud, also in a company's own apps. The core will get a general way for an app to keep groups. Until then: roles as a small list on a position, one place in the code that says who belongs to a department, a team, a position or a role at this moment, and the call between apps "who leads this person, who stands in". Give no rights yourself and make no groups.

## 2026-12-30, 13:00: reading of 1d8d56fb. It looks good; NOT FIT yet

New sign: `agents/icons/orgchart.svg` (see COMMON). In the side strip "Depart-ments" is broken in two: use a shorter word there ("Teams" / "Bereiche") or let the kit show it whole.

To mend first, each with a test that is red before (later the chart carries rights in the whole cloud, so whoever writes "who belongs where" gives rights):

1. `src/keep.rs:82,104-115`, `src/state.rs:111-133`, `src/profile.rs`: editing one chart changes title and department of a person in EVERY chart. Until the core has them (0.8.4), keep them by chart and person; undo brings them back.
2. `src/planned.rs:58-82`: on its day a planned change is checked again: the account and the right of its author NOW, and the tree now. Otherwise it stays, with the reason, for a full editor.
3. `src/charts.rs:84`: a new chart begins private; "everybody in the company" is offered only when guests can be left out. Until the platform can say who is a guest, offer groups. A test with a guest.
4. `src/edit.rs:79-118,148-160,132-145`, `src/access.rs:98-104`: a lead who may edit their part: people already there, phone, place, order below them. Adding accounts, departments, titles and roles only by full editors. Second lead and deputy must lie in the lead's part.
5. `src/state.rs:8,135-208`, `src/keep.rs:10,79-101`: read and write in parts by SIZE (512 KiB per answer, 1 MiB per call). A test with the longest allowed fields, 20 people in a position, 5,000 positions.
6. Planned changes hold only what was changed, not the whole list of holders; only the author or a full editor calls them off; a day given on "new position" is kept; the job works in portions.
7. "Changes" is hidden from those who may not see it; leads see their own part.
8. Import (`import/known.rs:51-73`, `import/plan.rs:119-132`): never by name onto another account; open positions one to one; somebody who left does not come back double.
9. `import/read.rs:101-110`: limit the unpacked size and the cells BEFORE the sheet is built; a hostile xlsx as a test.
10. Rights are asked after the chart is locked; `leaving.rs:28-31` clears all positions, not the first 50; `GET /import` only for editors; functions over 60 lines in `surface/tree.ts` and `surface/tree/pointer.ts`; `page/texts/de.ts:173`; one word in German: "Stelle".

Then the ONE place that says who belongs to a department, team, position or role now, then steps 3 to 5. A table that goes out as CSV keeps cells beginning with `=`, `+`, `-`, `@` as text.

## Reading of 0aec20a1 (30 December): fit for a first release

It goes into `main`. One small thing to push after it: `src/screens.rs:240` uses `access::open` while taking over uses `access::locked`; a tick in a second tab during the take-over can write the old `step` back. Use `access::locked` there too, with a test. From the first release on a migration is never edited again, only added.

## Second version (2 January)

Your first version is in the store and all cures of the last reading are in `main`. First bring `app/orgchart` up to date: merge `origin/main`, take the `main` side for `.github`, `release-please-config.json` and `sdk.commit`, drop nothing of your own folder. Stay on the SDK that `sdk.commit` names; what a.cloud 0.8.5 brings comes later with its own note. From now on a migration is only added, never edited: 0.1.0 is installed by people. Every new migration is tested on a database of 0.1.0 with rows in it.

In this order, each point with a test that failed before, pushed when done:
1. **The one place** that says who belongs to a department, team, position or role, with STABLE ids: a department is a thing of its own now, no longer a word, and renaming it changes no id. Existing charts are taken over by a migration; two departments of the same name under different leads stay two. Groups kept by apps will stand on this, so ask in the status if something is unclear.
2. Steps 3 to 5 of your plan, in your order.
3. The directory as a list beside the drawing: search, filter by department, place and skill, and a page for each person.
4. Printing and PDF of a large chart over several pages.
5. 5,000 positions: time to open, to search and to move one, written down.
The defaults stay: nobody adds themselves, planned changes are seen only by those who may edit.

When the points are done: news for people at the top of `listing.toml` (`version = "next"`, English and German, plain words), the whole `./build.sh test orgchart` once on the last commit, and "Ready for the second version: <commit>" in the status with what was not checked. The lead reads it, and the owner decides about the store.
