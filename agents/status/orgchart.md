# Org chart: status

Branch `app/orgchart`, folder `plugins/orgchart`. Order: `agents/orgchart.md` on `lead/briefs`.

## State

**Steps 1 and 2 are done and can be read and tried.** Of step 3 the server part and the settings page are there, also with tests. Next: a look over step 3 with several accounts in the browser, then step 4 (CSV, picture, PDF, Files, printing), then step 5.

| | |
| --- | --- |
| ![](orgchart/chart.webp) The tree with a card | ![](orgchart/moved.webp) Dragging to another lead |
| ![](orgchart/preview.webp) What an import will change | ![](orgchart/departments.webp) Departments |
| ![](orgchart/dark-de.webp) Dark, German | ![](orgchart/changes-de.webp) Changes, German |
| ![](orgchart/phone.webp) On the phone, a list to walk | ![](orgchart/phone-dark-de.webp) The card on the phone |
| ![](orgchart/big.webp) 5,000 people | |

All people in the pictures are made up.

### Checked

`./build.sh test orgchart` passes: 54 server tests on PostgreSQL, 1 for texts, 20 for the pages. `acloud-plugin package` writes 0.98 MB.

By a script in Chromium on a.cloud 0.8.3, with the development build:

- 60 people imported from CSV, one dragged to another lead, taken back, found by title and opened. Tree at 1440 px, list at 390 px, light and dark, both languages.
- Two windows: an undo that would overwrite the other window's change is refused, says why and offers "Show the newest".
- Keys: walking, opening a branch, `m`. The browser reports a tree with levels, places and open or closed, in reading order.
- Touch: pinching zooms, one finger moves the drawing, holding a card opens the menu with "Move to…".
- Two people in one position, roles.

### 5,000 people

Measured the same way, on a machine with 4 cores where server and browser run together, one run each. "Slowed" is Chromium's own slowdown of the processor by four.

| | normal | slowed |
| --- | --- | --- |
| Preview of the CSV with 5,000 rows | 0.8 s | |
| Taking it over | 1.3 s | |
| Page opened until the first cards stand | 0.5 s | 1.5 s |
| Moving and zooming with all branches open | 60 pictures a second | 60, single ones up to 50 ms |
| Opening all branches, longest picture | 17 ms | 117 ms |
| First key in the search until the person is shown, 7 letters | 0.4 s | 0.6 s |
| List of people | 0.5 s | 1.6 s |

**A chart holds at most 6,000 positions.** The platform stops a request after a fixed amount of computing. 6,000 can be brought, all changed and all undone in one request each; a preview of 10,000 was stopped. The test kit does not count this, so no test guards it.

### Not checked

- **Guests.** See "Needs from the core".
- Title and department in the core: a.cloud 0.8.4 and its SDK are not out. `src/profile.rs` has the step that moves them over, tested only against a stand-in.
- Several accounts in the browser (leads who edit their part, hidden fields): only server tests so far.
- A change with a day, Excel files, and offering "second lead" for somebody who has a position: server or page tests, not by hand in the browser.
- Firefox, Safari, a real phone, and a real screen reader.
- 5,000 people on a phone.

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
| Picture and PDF of the chart (Personio) | step 4 | |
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
| `profile` | title and department of people with an account, until the core keeps them. Only `src/profile.rs` knows this table |
| `change` | who changed what and when, with the position before and after. Undo and history are made of it |
| `planned` | a change that waits for its day |
| `import` | a file that was read and not yet taken over |

Every change, by form, by dragging, by import, by its day or by undo, goes one way: `src/write.rs` gets how the positions shall look, locks the chart, checks for circles, writes, and notes before and after.

**Rights.** A chart is a thing of the platform with `view`, `edit` and `share`. It begins as visible to everyone; whoever has `share` narrows that. Who may not see it gets "not found". A lead may be allowed to change what is below them, and everybody their own phone and place.

**Screens.** One strip at the side (at the foot on a phone): Chart, Departments, People, Changes. The card is a side panel. On a phone the chart is a list to walk through. Search is the field in the bar of a.cloud.

**Speed.** The page gets the whole chart once, as columns of numbers and names; the surface draws only what is in sight.

## Decisions I took, with the question open for the lead

- **Who begins a chart:** administrators of a.cloud. Otherwise anybody could publish "the company" to everyone.
- **One person has one position in a chart.** For a second task there is the second lead, or a second chart.
- **An empty cell of an import changes nothing.** So a file without phones does not delete phones.
- **Two people in one position and an import:** a row for one of them changes the position of both, because title and lead belong to the position. The preview shows it. Proposal: leave it; the other way, giving the person a position of their own, would tear pairs apart whenever a title changes.
- **On touch, dragging a card moves the drawing**; to move a person, hold the card and choose "Move to…". Otherwise people are moved by accident.
- **Departments are words, not things of their own**, as in the profile of the core. The lead of a department is who stands highest in it.

## For the lead when merging

- `build.sh` names the app under `coming`, as LaTeX is. The test in `.github` compares this with `COMING` in `.github/release.py`, which I may not change: it needs `COMING = ("latex", "orgchart")`, otherwise that test fails.
- `release-please-config.json` and `.release-please-manifest.json` are unchanged: the same test allows only released apps there. They follow with the first release.

## Needs from the core

- `directory.positions` and `profiles.set-position` in the SDK (known, comes with 0.8.4).
- **Who is a guest.** Neither the SDK nor a.cloud 0.8.3 tells an app that an account is a guest, and "everyone" means every account. So a new chart would be visible to guests too, and I cannot test the rule you gave. Smallest general form: a mark on the person who asks, and a grantee "everyone but guests". The app would use both in `src/charts.rs` and `src/access.rs` only. Until then an administrator can take "Everyone" away and name groups.
- **Computing used, in the test kit.** `TestApp` counts calls but not computing, so an app learns only in a real cloud that a request is too heavy. A number to ask for after a visit would do.
- **The picture of a person** by their id, for `Avatar`, avatar marks and a surface. Now only initials can be drawn. Also for Chat, Contacts, Projects.

## Needs from the kit

- **A field for several free words** (chips without a list to choose from), for roles. Now a text field with commas. Not urgent.
