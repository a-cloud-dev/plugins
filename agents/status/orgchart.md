# Org chart: status

Branch `app/orgchart`, folder `plugins/orgchart`. Order: `agents/orgchart.md` on `lead/briefs`.

## State

**The ten points of the reading are mended, and steps 1 to 5 are built.** Ready to be read again.

| | |
| --- | --- |
| ![](orgchart/chart.webp) The tree with a card | ![](orgchart/moved.webp) Dragging to another lead |
| ![](orgchart/lead.webp) What a lead may change | ![](orgchart/preview.webp) What an import will change |
| ![](orgchart/export.webp) Print and export | ![](orgchart/export-dark-de.webp) The same, dark, German |
| ![](orgchart/dark-de.webp) Dark, German | ![](orgchart/changes-de.webp) A planned change and the history, German |
| ![](orgchart/departments.webp) Teams | ![](orgchart/big.webp) 5,000 people |
| ![](orgchart/phone.webp) On the phone, a list to walk | ![](orgchart/phone-dark-de.webp) The card on the phone |
| ![](orgchart/export-phone-de.webp) Export on the phone | ![](orgchart/export-phone-dark.webp) The same, dark |

All people in the pictures are made up.

### The ten points

The new tests were red before the change. The points touch the same files, so most of them are in one commit.

| | What is so now | Tests in |
| --- | --- | --- |
| Sign, strip | The new sign, unchanged. "Teams" and "Bereiche". In German "Organigramm" and "Änderungen" broke too: now "Aufbau" and "Verlauf" | by eye |
| 1 | Title and department by chart and person. Undo brings them back | `changing`, `leaving` |
| 2 | On its day a planned change is checked with the account and the rights of its author, and the tree, as they are then. Otherwise it stays, with the reason | `later` |
| 3 | A new chart is private. "Everyone" is not offered, and refused if sent. A person outside the group stands in for a guest | `settings` |
| 4 | Leads: phone, place, order, second lead and deputy, all from their part. The form shows them nothing else | `leading` |
| 5 | Reading and writing by size, in the page too. 5,000 positions with the longest fields and up to 20 people each | `large` |
| 6 | Planned changes hold only what was changed. Only the author or a full editor calls one off. A day on "New position" is kept. The job takes 20 at a time | `later`, `leading` |
| 7 | "Changes" is hidden from those who may not see it, and answers "not found". Leads see their part | `leading` |
| 8 | A name never lands on another account. Open positions are matched one to one. Who left does not come back double | `importing` |
| 9 | Size and cells are limited before a sheet is built. The hostile file made the old code ask for 550 GB | `reading` |
| 10 | Rights after the lock; all positions of somebody who left; `GET /import` for editors only; functions under 60 lines; the German texts | `leading`, `leaving`, `importing` |

**Found while mending 5, only a real cloud shows it:** the longest fields broke the limit for computing at the preview and the limit for an answer when the chart was opened. Excel files with many extra columns failed too. All three are mended, see "Limits" in the README.

### Checked

- `./build.sh test orgchart` passes: 99 server tests on PostgreSQL, 1 for texts, 39 for the pages.
- `acloud-plugin package` writes 1.76 MB.

By scripts in Chromium on a.cloud 0.8.3, with the development build:

- **Three accounts.** A chart shared with a group of two. The lead in it saves a phone below them, sees Changes only for their part, and gets no settings and no import. The other one can only correct their own details; Changes is "not found". The third, outside the group, gets "not found" on every page and finds nobody in the search of the cloud.
- A new position with a day waits under "Planned". An old `.xls` and a too large workbook are refused in words.
- Import, dragging, undo, search, keys, touch and the notice when somebody else was faster, from the first reading.
- Export of 60 people: PDF 31 KB in about 0.8 s, picture 723 KB, list 8 KB. Files asks for a folder once and then writes the same file. Names in Polish, Cyrillic, Greek and Vietnamese can be selected in the PDF; Chinese and Arabic ones are drawn as pictures.

### Large charts

One run each, on a machine with 4 cores where server and browser run together.

| | 5,000 usual rows | 6,000 usual rows | 6,000 with the longest fields, in three lists |
| --- | --- | --- | --- |
| Preview | 0.4 s | 0.3 s | 0.3 to 0.9 s each |
| Taking over | 1.4 s | 1.3 s | 0.8 s each |
| Opening the chart | 0.5 s | 0.5 s | 1.3 s |
| Undo | 2.1 s | 1.6 s | 1.6 s (2,000 changed) |

- PDF of 5,000 people: 164 pages A4, made in 2.3 s. The picture is refused in words at this size.
- Moving and zooming with all branches open was measured at the first reading: 60 pictures a second.
- After all load tests 52,266 positions stood in the search of the cloud and none was missing. While more than 10,000 entries wait there, the cloud turns new ones away; the app's job comes back for them.

### Not checked

- **Real guests.** The platform does not tell an app who is one.
- Title and department in the core: a.cloud 0.8.4 and its SDK are not out. The step that moves them over is tested only against a stand-in.
- Computing used by the release build. All limits were found with the development build.
- Firefox, Safari, a real phone, a real screen reader, a real printer. 5,000 people on a phone.
- A page that is open while its sharing is taken away keeps its picture until the next load.

## What people do most, in order

1. Find somebody by name, title or department, and see who leads them.
2. Look at one person's card: what they do, how to reach them, who stands in for them.
3. Walk up and down from one person to the next.
4. See a whole department.
5. (Few people) Move somebody to another lead, change a title, add somebody new, open a position.
6. (Few people) Bring the list from the personnel program again, and see first what would change.
7. (Few people) Print the chart or put it into a presentation.

## Table of functions

Measured against the public help pages of Personio (org chart), Pingboard/Workleap and Microsoft (Org Explorer, Organization tab of Teams). Most needed first.

| Function there | Here | When, or why not |
| --- | --- | --- |
| Tree from the top, branches open and close | step 1 | |
| One person in the middle with leads, peers and reports (Microsoft) | step 1 | |
| Search by name | step 1 | also by title and department |
| Card with title, department, place, lead, contact | step 1 | |
| Number of reports, direct and all (Microsoft) | step 1 | |
| View by departments (Personio) | step 1 | |
| List to filter (Personio, Pingboard) | step 1 | |
| Dotted line to a second lead (Personio, Pingboard) | step 1 shown, step 2 kept | |
| Open positions in the chart (Pingboard) | step 2 | |
| Assistant of a manager (Pingboard) | partly | a deputy is named on the card; a place of its own beside the lead: later |
| Import from a table (Pingboard) | step 2 | CSV and Excel |
| Move by dragging | step 2 | with undo |
| Changes that begin on a day | step 2 | |
| Who may see and change it | step 3 | |
| Fields only some may see (Personio) | step 3 | |
| Picture and PDF of the chart (Personio) | step 4 | also printing, CSV and saving into Files |
| Other apps and assistants ask who leads whom | step 5 | with the rights of whoever asks |
| Pictures of people | no | needs the core, see below |
| Draft of a new structure to compare (planning) | later | a change with a day covers the common case |
| Roles such as "First aid" (owner's wish) | step 2 | a small list on the position, also in search and import. Groups for rights: when the core has them |
| Birthdays, new-hire notices, praise | left out | it is not a personnel file |

## Design on one page

**The tree is made of positions, not of people.** A position has a title, a department, a lead, a second lead and a deputy, and none, one or several people. So a person who is gone leaves an open position, and the team stays where it was.

| Table | Holds |
| --- | --- |
| `chart` | one company or tree: name, time zone, what is allowed |
| `seat` | a position: title, department, place, lead, second lead, deputy, roles. Removed ones are only marked, so undo brings them back |
| `holder` | who sits there: account or only a name, address, phone, place, first day |
| `profile` | title and department of people with an account, by chart, until the core keeps them. Only `src/profile.rs` knows this table |
| `change` | who changed what and when, with the position before and after. Undo and history are made of it |
| `planned` | a change that waits for its day: only what was changed, and by whom |
| `import` | a list that was read and not yet taken over |
| `filed`, `offered` | where a chart was saved in Files; what waits two hours for its download |

Every change, by form, by dragging, by import, by its day or by undo, goes one way: `src/write.rs` gets how the positions shall look, locks the chart, checks for circles, writes, and notes before and after.

**Rights.** A chart is a thing of the platform with `view`, `edit` and `share`. It begins as private; whoever has `share` gives it to people or groups. Who may not see it gets "not found". A lead may be allowed to change phone, place and order of the people below them, and everybody their own phone and place.

**Screens.** One strip at the side (at the foot on a phone): Chart, Teams, People, Changes, Import, Export. The card is a side panel. On a phone the chart is a list to walk through. Search is the field in the bar of a.cloud.

**Speed.** The page gets the chart as columns of numbers and names, a very large one in parts; the surface draws only what is in sight.

## Decisions I took, with the question open for the lead

- **Who begins a chart:** administrators of a.cloud. Otherwise there would soon be several charts of "the company".
- **One person has one position in a chart.** For a second task there is the second lead, or a second chart.
- **An empty cell of an import changes nothing.** So a file without phones does not delete phones.
- **Two people in one position and an import:** a row for one of them changes the position of both, because title and lead belong to the position. The preview shows it. Proposal: leave it; the other way, giving the person a position of their own, would tear pairs apart whenever a title changes.
- **On touch, dragging a card moves the drawing**; to move a person, hold the card and choose "Move to…". Otherwise people are moved by accident.
- **An import matches by account or address first.** A name alone matches only somebody without an account, and only if the name is there once.
- **Old `.xls` files are refused in words.** Their size cannot be limited before they are read.
- **A lead calls off only their own planned changes.**
- **Departments are words, not things of their own**, as in the profile of the core. The lead of a department is who stands highest in it.

## For the lead when merging

- `build.sh` names the app under `coming`, as LaTeX is. The test in `.github` compares this with `COMING` in `.github/release.py`, which I may not change: it needs `COMING = ("latex", "orgchart")`, otherwise that test fails.
- `release-please-config.json` and `.release-please-manifest.json` are unchanged: the same test allows only released apps there. They follow with the first release.

## Needs from the core

- `directory.positions` and `profiles.set-position` in the SDK (known, comes with 0.8.4).
- **Who is a guest.** Neither the SDK nor a.cloud 0.8.3 tells an app that an account is a guest, and "everyone" means every account. So "everyone" is refused until then. Smallest general form: a mark on the person who asks, and a grantee "everyone but guests". The app would use both in `src/charts.rs` and `src/access.rs` only.
- **Computing used, in the test kit.** `TestApp` counts calls but not computing, so an app learns only in a real cloud that a request is too heavy. The same goes for the 1 MiB a page may answer. A number to ask for after a visit would do for both.
- **The picture of a person** by their id, for `Avatar`, avatar marks and a surface. Now only initials can be drawn. Also for Chat, Contacts, Projects.

## Needs from the kit

- **The date field drops what it cannot read, without a word.** In English `3/1/2027` is understood; `2027-03-01` or "next spring" empties the field while the form is being sent. So a change meant for March happens now. It should also read `2027-03-01`, and stop the form for the rest. The app cannot see that something was typed.
- **Long words in the strip** break in two ("Organi-gramm"). The app uses shorter ones now.
- **A field for several free words** (chips without a list to choose from), for roles. Now a text field with commas. Not urgent.
