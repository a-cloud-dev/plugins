# Scorecard: Projects against Jira

State of 2026-12-23. The yardstick is Jira as its public documentation describes it. A line counts only with a test (`tests/…`, `page/…`) or a use in the browser on a real server (**B**). Weight: 3 daily, 2 weekly, 1 seldom.

**Not finished.** Stages 1 and 2 are complete apart from card colours, stage 3 apart from the drawn workflow, stage 4 is complete, stage 5 is open. The page has 117,850 bytes when compressed, of 250 KB. Checked with SDK 25bc533 and a.cloud 49d1ecae: `acloud-plugin check`, `test` and `build` are green, 135 tests of the server and 43 of the page.

**The most serious fault so far was found and fixed in the last round:** members and viewers who are not administrators got "No access" on the backlog, the issue list and every open issue. The page asked for the shares of the project, which the server answers for administrators only; the test kit answers everybody, so every test was green. Now 18 pages were opened on the real server as a member and as a viewer: all open, only the settings are refused, and an issue with a security level is hidden from both (`tests/access.rs`, B). Members added by an administrator can be chosen in an organisation of any size; members of a group only once they have an issue (core).

## Daily and weekly work

| Function | Weight | State | Proof or what is missing |
| --- | --- | --- | --- |
| Create an issue in a dialog, "Create another" | 3 | done | B, `page/page.test.ts` |
| Create in a line at the end of a list or for a column | 3 | done | B: typed in the backlog, in a sprint and with the plus of a column; on a board the line stands above the columns, the entry inside a column arrives with the next SDK |
| Edit summary, description, assignee, priority, labels, points, dates, estimates, components, versions, own fields | 3 | done | `tests/domain.rs`, B |
| Change status by drag, by choice, by key | 3 | done | `tests/workflow.rs`, `page/page.test.ts`; key `s`, B |
| Comments with mentions | 3 | done | `tests/collaboration.rs` |
| Comment only for a role | 2 | done | `tests/collaboration.rs`; not found by the search and not told to people who may not read it |
| Watch, vote, links, subtasks, attachments, log work | 2 | done | `tests/collaboration.rs`, `relocation.rs`, `workflow.rs`, B |
| Clone, move to another project, convert to a subtask and back | 2 | done | `tests/relocation.rs`, B |
| History with old and new value | 2 | done | `tests/domain.rs`, B |
| Flag an issue | 2 | done | `tests/workflow.rs`; mark on card, row and page, query `flagged is not empty` |
| Archive an issue | 1 | done | `tests/archive.rs`, B: with its subtasks, by administrators, one or many; leaves boards, backlog, reports of open work and searches; can be read and restored; found with `archived is not empty` |
| Board: columns, limits, swimlanes, card fields, quick filters | 3 | done | `tests/boards.rs`, B |
| Board: filter by several people at once, type, epic, label; the address keeps it | 3 | done | `page/choice.test.ts`, B; first names instead of faces, a pressable face needs the core; `pictures/6-board-filter.webp` |
| Several boards, boards over projects | 2 | done | `tests/boards.rs`, B: "Create board" in the menu of the board, then "Include all projects you can open" and a quick filter |
| Days in column | 1 | done | B: board of the example project opened, age on the card, beside the points |
| Card colours | 1 | missing | core |
| Backlog: create, start, change, complete, delete sprints | 3 | done | `tests/screens.rs`, `tests/domain.rs`, B: create, rename, start and change the dates of a running sprint, by mouse; dates can also be planned before the start |
| Backlog: drag to a sprint and to another place, move to the top or bottom | 3 | done | `tests/planning.rs`, B: also with 1,500 rows |
| Backlog: several sprints at once, capacity | 2 | done | `tests/domain.rs`; the board shows all running sprints or one |
| Points per person in every sprint | 1 | done | B: added up by hand from the nine rows of a sprint; one line under the name of the sprint |
| Project templates: Scrum, Kanban, bug tracking, simple tasks | 1 | done | `tests/templates.rs`, B: own types, statuses, columns; bugs start with a text to fill in |
| Backlog: epic panel, filter by version | 1 | done | `tests/gathered.rs`, B: the panel is folded with "Epics"; versions are a choice, not a panel |
| Issue list with columns, sorting, grouping, pages | 3 | done | `page/page.test.ts`, B |
| Query language with suggestions, saved and shared filters, export | 3 | done | `tests/queries.rs`, `surfaces.rs`, `page/choice.test.ts`, B: the empty field offers two ready queries and five fields, then the names of projects, statuses, types, sprints, labels and people; "Save filter" stands beside the field; `pictures/6-search-words.webp` |
| Query functions, `was`, `changed` with who and when, own fields compared and sorted | 2 | done | `tests/queries.rs`; no `membersOf`, the directory does not name the members of a group |
| Bulk change: status, sprint, assignee, priority, version, label, order, archive, delete | 2 | done | `tests/workflow.rs`, B; 1000 at a time in the backlog, 200 per page of the list, as many as Jira |
| Roadmap with bars, dependencies, progress, folding | 2 | done | `tests/planning.rs`, B: the end of a bar moved with the mouse; a dependency drawn with the mouse; overlaps are named in words, issues without dates counted and listed |
| Releases with progress | 2 | done | `tests/workflow.rs` |
| Burndown, velocity, flow, throughput | 2 | done | right numbers, `tests/workflow.rs`; charts, B; the line slopes between days, steps need the core |
| Burnup, sprint report, cycle time, time in status, workload, time tracking | 2 | done | right numbers, `tests/workflow.rs`, B |
| Epic report and version report | 1 | done | `tests/gathered.rs`, B: done and open issues, points, issues without an estimate, and the day it may be ready at the pace of the last 30 days; 64 and 30 ms with 10,000 issues |
| Dashboards with gadgets | 2 | done | `tests/dashboards.rs`, `tests/surfaces.rs`, B: several named dashboards, shared with people and groups (each sees only their own issues), gadgets edited and moved; list, count by one or two fields, created and resolved per week; also the progress and the burndown of running sprints. Wallboard: `page/ahead.test.ts`, B, `pictures/5-wallboard.webp`; four gadgets at a time, turns and loads again every 20 seconds, can be paused, opens by its address |
| Notifications, reminders | 3 | done | `tests/surfaces.rs`, `agenda` |
| Rules (automation) | 2 | done | `tests/automation.rs`, `tests/surfaces.rs`, B: created, moved, field changed, commented, every day; conditions in the search language; “otherwise”; branches to parent, subtasks and linked issues; twelve actions; words filled in; templates; on and off; log. Rules do not set off other rules. Also when a sprint starts or is completed and when a version is released. Missing: web requests (waits for the http client) |
| Workflow: statuses, allowed steps, conditions | 2 | done | `tests/workflow.rs`, B: per step who may take it, what it needs first (eleven fields, own fields, logged work, everything below done) and who gets the issue afterwards; more afterwards with rules. Creating an issue directly in a status asks for the same. One workflow per type: `tests/workflow_types.rs`. Missing: a picture of the workflow (`Graph`, next SDK) |
| Issue types, own fields, components | 1 | done | `tests/domain.rs`, `tests/layout.rs`, B: every type has its needed fields, its hidden fields and a template for the description; needed fields appear in the dialog and cannot be emptied later. An import and a rule do not ask for them. |
| Roles viewer, member, administrator; groups | 2 | done | `tests/access.rs` |
| Import and export as CSV | 1 | done | `tests/surfaces.rs`: also takes a Jira export with its column names, people, status, epics and subtasks; rows changed on the way are listed. At most 1000 rows and 1 MiB per file |
| Rights per action | 1 | done | `tests/rights.rs`, B: per project the lowest role for commenting (also viewers), starting and completing sprints, archiving and deleting; foreign people and people without the right refused |
| Issues only some may see | 1 | done | `tests/secrecy.rs`, B as another person: security levels by role or by person, hidden in lists, searches, counts, reports, links and notices; `pictures/3-security.webp` |
| Shared settings for several projects | 1 | done | `tests/shared_settings.rs`, B; `pictures/3-shared.webp` |
| Roadmap over several projects, dependencies, team capacity, scenarios | 1 | done | `tests/plans.rs`, B: "Plan", with "Try out"; `pictures/4-plan-after.webp` |
| Notification rules per person | 1 | done | `tests/quiet.rs`, B: six kinds and single projects |
| Goals, time sheets | 1 | done | `tests/ahead.rs`, `page/ahead.test.ts`, B; `pictures/3-goals.webp`, `pictures/3-timesheet.webp`; an issue names its goals and leads to them, `pictures/5-issue-goal.webp` |
| Default values per type: priority, assignee (lead or creator), labels, own fields | 1 | done | `tests/layout.rs`, `page/ahead.test.ts`, B: shown in the dialog, also used by quick entry and rules; an import keeps its own values. Who empties a field in the dialog keeps it empty |
| Forms, service desk, development links, webhooks, issues from mail | 1 | missing | stage 5 |

## Effort of the main tasks

Clicks and keys, without typing the text. "Jira" is counted from its documentation; seconds could not be measured there because no Jira is at hand.

| Task | Here | Jira |
| --- | --- | --- |
| Create an issue | 2 clicks, or 1 click and Enter in a list | 2 clicks |
| Change the status on the issue | 2 clicks | 2 clicks |
| Start a sprint | 2 clicks | 3 clicks |
| Move an issue into a sprint | 1 drag, or 2 clicks | 1 drag |
| Change the status of several checked issues | 3 clicks after checking | about 8 clicks |
| Log work | 3 clicks; in the time sheet 1 click on the row, then a time and Enter or Tab for each day; the field of today has the focus | 2 to 3 clicks |
| Assign to me | key `i` | key `i` |
| Comment | 1 click, `mod+enter` sends | key `m`, `mod+enter` sends, **better there without a mouse** |
| Change priority, sprint, labels or points | field in sight | field in sight |
| See which issue starts too early | 0, it is written below the plan | open the warnings of the plan |

## Clearly better than Jira

1. An issue that moved to another project still answers to its old key, and anyone who may read both projects can put a board over all of them; no site administrator is needed.
2. Changing many issues takes 3 clicks instead of about 8.
3. The plan says in words what is wrong and by how many days, and which issues have no dates.
4. Plan over several projects, goals, time sheets and security levels are part of it, not of a dearer edition or an extra app.
5. A new project can start with an example that fills board, backlog, roadmap and reports, and is told apart by its label.
6. It runs on the own server, complete in German and English.

## Speed

Release build of a.cloud 49d1ecae, PostgreSQL 16 on the same machine (4 cores), project with 10,000 issues, 50 sprints (47 closed with 7,000 issues, one running, two planned) and 10,000 comments. Measured with `fetch` in a browser on that machine as the full round trip of the page request, 6 calls each, two runs one after the other, so the server's share is lower. Going from 23 to 50 sprints changed nothing that is larger than the spread between two runs.

| Page | Median ms, first run | Slowest | Median ms, second run | Slowest | KB |
| --- | --- | --- | --- | --- | --- |
| work | 35 | 77 | 44 | 151 | 40 |
| board | 31 | 32 | 34 | 37 | 40 |
| backlog, first 100 rows and all sprints | 85 | 88 | 79 | 83 | 77 |
| issues | 60 | 63 | 68 | 77 | 32 |
| issues, text search | 99 | 99 | 80 | 88 | 31 |
| issues, query | 55 | 58 | 52 | 56 | 31 |
| board with an open issue | 58 | 59 | 62 | 73 | 64 |
| issue | 46 | 51 | 62 | 71 | 28 |
| roadmap | 76 | 85 | 88 | 96 | 182 |
| plan over four projects | 76 | 93 | 100 | 108 | 182 |
| releases | 18 | 19 | 18 | 19 | 4 |
| reports, burndown | 32 | 32 | 31 | 34 | 16 |
| settings | 34 | 40 | 32 | 34 | 7 |
| dashboard, over all 10,000 issues | 99 | 109 | 96 | 100 | 8 |
| search | 48 | 55 | 57 | 60 | 32 |
| directory | 25 | 27 | 24 | 27 | 6 |
| time sheet | 34 | 38 | 32 | 35 | 5 |
| goals | 19 | 21 | 20 | 20 | 4 |
| small board | 29 | 29 | 26 | 29 | 12 |

Every median is at 100 ms or below, but not every call: the first call of "Your work" after a pause took 151 ms, the plan up to 108 and the dashboard up to 109. A third run, taken while the plugin was being built on the same machine, had the text search at 101 and the backlog at up to 104. Of the 99 ms of the text search 36 are one statement that reads all texts (full text search is announced for the core); of the dashboard 45 are statements of the platform for its 114 calls.

The same pages with 5,000 issues in one project (1,500 open), 11 calls each:

| Page | Median ms | Slowest ms |
| --- | --- | --- |
| board | 37 | 72 |
| backlog | 72 | 83 |
| board with an open issue | 58 | 77 |
| search for a word | 75 | 87 |
| search with a query | 41 | 57 |
| plan | 64 | 69 |
| roadmap | 60 | 71 |

What a page asks for later, with 10,000 issues: words for the search 28 (slowest 35), fields of the create dialog 37 (45), epics for a goal 21 (24).

Host calls of a page, counted in the log of PostgreSQL: the board went from 26 to 9, which took it from 55 to about 35 ms. The backlog makes 15, the issue list 13, the roadmap 11; four of them find the people who may be assigned.

A backlog with 1,500 rows on the page: 165 to 193 ms on the server, 2.4 s until the first rows stand in the browser; a dragged row stands in its new place within 100 ms. More rows do not fit into one message of the page (core).

Queries, with 30,000 status changes added:

| Query | Median ms | Slowest ms |
| --- | --- | --- |
| `status was "To Do"` | 83 | 103 |
| `status was not Done before -1d` | 92 | 103 |
| `status changed to Done after -30d` | 47 | 53 |
| `assignee was currentUser()` | 64 | 76 |
| `text ~ ladder` | 68 | 71 |

`was` took 99 and 107 ms on the same day before the last change. When more than half of the issues match, the statement now hands over the others, which are fewer. The slowest call is still a little over 100 ms; the statement itself takes 28 ms.

Actions on the same project, 7 calls each, one rule switched on that hears the change of a priority:

| Action | Median ms | Slowest ms |
| --- | --- | --- |
| create an issue | 39 | 50 |
| edit the summary | 48 | 55 |
| edit the priority, a rule is queued | 48 | 59 |
| move to a status | 51 | 60 |
| rank before another | 43 | 46 |
| comment | 46 | 57 |
| log work | 44 | 47 |
| change 100 issues at once | 214 | 222 |

Changing 100 issues took 1,965 ms two rounds ago. It is sent in portions of 25 with a progress bar.

## Screens looked at

| Screen | 1440 light | 1440 dark | 768 | 375 light | 375 dark | Empty | Error |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Your work | yes | yes | light, dark | yes | yes | no | - |
| Dashboard, wallboard | yes | yes | light | yes | yes | by test | a gadget with a wrong query, by test |
| Search, issue list | yes | yes | light, dark | yes | yes | yes | wrong query, yes |
| Board | yes | yes | light, dark | yes | yes | yes | - |
| Backlog | yes | yes | light, dark | yes | yes | yes | - |
| Issue | yes | yes | light, dark | yes | yes | yes | refused step, not found |
| Roadmap | yes | yes | light | yes | yes | yes | - |
| Plan | yes | yes | dark | yes | yes | yes | - |
| Time sheet, goals | yes | yes | dark | yes | yes | time sheet yes, goals by test | - |
| Releases | yes | yes | light, dark | yes | yes | yes | - |
| Reports | yes | yes | light, dark | yes | yes | yes | - |
| Settings, all eight parts | yes | yes | dark | yes | yes | yes | - |
| Board settings | yes | no | dark | yes | yes | - | - |

Loading, a lost connection and a failing server were tried on the project pages: a bar at the top while the old page stays usable, "No connection to the server" and "Something went wrong", and the page stays as it was.

Found this way and corrected: a wrong query named a position in a text nobody had typed; an empty project asked to change the filter; the button that deletes a status was cut off on the phone; the reason of a refused step was lost when it was taken with the key `s`; gadget buttons stood between title and content; on the phone the versions had lost their names; in finished rows everything but the title was struck through; an archived issue offered to write a comment; a long query could not be read. Open: at 768 px the summary in tables is cut short, that needs the core. At 768 px an open issue leaves the backlog about 90 px, so its titles disappear; the panel should cover the page there, which is the core's. An unknown address leads to "Go to my files" of the platform.

**Wrong until this round:** the backlog on a phone was marked as looked at, but epic, status and points covered the titles, so no title could be read (`7-phone-before`). It was found with a real phone profile instead of a narrow window. Now a row has its title, below it key, status and points (`7-phone-after`). Seven screens were opened again with that profile. A narrow window on a computer still shows the wide row (core, `useNarrow`).

## Languages, keys, screen readers

Every text exists in both languages, and none is unused: `page/messages.test.ts`. Nine screens were read in German on the real server. Keys: `c`, `/`, `.`, `j`, `k`, `n`, `p`, `o`, `a`, `i`, `s`, `g h`, `g d`, `g p`, `g r`, `g o`, `g t`, `mod+enter`. Tried in the browser: `j`, `s` with typing and Enter, `i`, `a`, `c` and Escape, `g d`, Tab to a row and Enter. On ten pages every button, field and link has a name and the headings are in order; no screen reader has been listened to.

## Answers to the first review

| Point | State |
| --- | --- |
| 1 Sorting and dragging in the backlog | done |
| 2 Empty sprint | cannot start; the empty board says what to do and leads to the backlog |
| 3 Create dialog | done, also `mod+enter`, B |
| 4 Quick entry | done |
| 5 Checking rows | done, also a range with shift |
| 6 Issue page | status at the top, empty fields under "More fields"; colour and the last pixels of alignment wait for the core |
| 7 Settings | colours by name, deleting apart at the bottom |
| 8 Phone | summary and status only, the rest is hidden; the tab bar waits for the core |
| 9 Speed | measured, see above |
| 10 Example data | done, a choice when a project is created |

## Answers to the later reviews

Pictures are in `pictures/`, `-before` and `-after` where a state before could still be taken.

| Round | Point | State | Picture |
| --- | --- | --- | --- |
| 2 | Reports as charts | done; steps need the core | `2-reports` |
| 2 | Sprint actions beside the name, epics as a panel | done | `2-backlog` |
| 2 | Drag rows between sprints | done | `2-backlog` |
| 2 | Roadmap with bars | done | `2-roadmap` |
| 2 | "From Projects" | in CORE-REQUESTS.md | |
| 2 | Epic as a coloured tag | done | `2-backlog` |
| 3 | Issue page, field by field | next section | `3-issue-after` |
| 3 | Board: points per column, age, epic, empty column | done; dots and entry in the column with the next SDK | `3-board-after` |
| 3 | Security levels, workflow per type, shared settings | done | `3-security`, `3-workflow`, `3-shared` |
| 3 | Plan over projects, notices, goals, time sheets | done | `4-plan-after`, `3-goals`, `3-timesheet` |
| 3 | Small texts, measuring | done | |
| 4 | 1 Done issues in "Open only" | done, `page/ahead.test.ts` | `4-plan` |
| 4 | 2 Red line where nothing is wrong | done: no red line at a finished issue; what is wrong stands below in words with the days, a tooltip needs the core | `4-plan` |
| 4 | 3 Issues without dates | counted and listed, one tap opens the issue; a sprint gives its dates; pale bar and dragging into the empty line need the core | `4-plan` |
| 4 | 4 Empty description, "Add" | partly: the button names what it adds and stands beside status and person; the edge of the empty field needs the core | `4-issue` |
| 4 | 5 Comment field | partly: own picture beside it, `mod+enter`, the audience behind a lock and only when there is a choice; the edge needs the core | `4-issue` |
| 4 | 6 "Epics" and "All epics" | done: one control | `4-issue` |
| 4 | 7 Order on the phone | done: title, status and person, description, "Details" folded and remembered | `4-phone` |
| 4 | 8 Titles on one line | nearly: keys are filled up to one length, 1 to 6 px are left because letters differ in width; a fixed column needs the core | `4-issue` |
| 4 | 9 Cards | done: epic strong with its colour, labels plain, points and age together at the right edge, at the top because the core has no place at the bottom | `4-cards` |
| 4 | 10 This file | done | |
| 4 | Host calls of the board below ten | done: 9 | |
| 5 | 1 Details closed | done: open on a wide screen, closed on a phone, remembered per person and browser; labels and points stand there also when empty | `7-details-before` |
| 5 | 2 Time sheet | mostly: the week shows at once with the issues logged on in the last four weeks or in progress with the person; "Enter times" on a row opens one field per day, Enter logs it. Typing inside the cell needs the core. "Log work" starts with today | `7-timesheet-before` |
| 5 | 3 Board filters | done, see above; people show only when others than oneself have issues on the board | `6-board-filter` |
| 5 | 4 Issue on its own page | was there: the address in a notice and "Open as full page" lead to two columns, details right; B | `7-issue-page` |
| 5 | 5 Finding the query language | done. Fields were offered before; values of labels and people, and all values in the search over projects, are new | `6-search-words` |
| 5 | 6 Create dialog | done: the description is a line that opens, sprint, epic and labels behind "More fields" | `6-create` |
| 5 | 7 Dashboard and goals | done: four gadgets with one click, an epic can be chosen with a new goal | `6-dashboard-ready` |
| 5 | 8 Small things | done: the button says "Delete", a card shows two labels and "+2" | `6-board-filter` |
| 5 | Against the original with 5,000 issues | half: measured here, see "Speed". The original in `originals/projects` is a selection of its files without a build file, and names no times, so it cannot be run or timed | |
| 6 | `Grantee::Everyone` | half: no `match` names all cases any more, so the branch should build with both versions, which could not be tried because the coming SDK is not published. "Everyone" has its own mark `everyone` from the server, a name in both languages, a level that can be changed by the number of the share, and can be removed (`page/columns.test.ts`). Giving it the first time needs the new case and follows with the SDK | - |
| 6 | 1 Time sheet | mostly: every empty day of the own week shows a plus, the row under the mouse is marked and a click on it opens the fields with the focus on today; Tab goes to the next day; `1h 30m`, `1.5`, `1,5`, `.5` and `90m` are understood; total at the end; "Weekend" is a switch that is remembered. With seven days the total moves below the title and Sunday needs scrolling at 1440 px. Typing in the cell itself and arrow keys need the core | `7-timesheet-before`, `-after` |
| 6 | 2 Backlog rows | done: epic, status, points and person stand in columns of one width, also across sprints; long epics are cut. The width is filled with spaces measured for the font of the platform until lists have columns (core) | `7-backlog-before`, `-after` |
| 6 | 3 "Details" | done: a heading with "Hide ▴" and "Show ▾" at its right; an arrow before the heading needs an icon of the core | `7-details-before`, `-after` |
| 6 | 4 Issue on its own page | was there: `/apps/projects/HARB/issues/HARB-5`, also "Open as full page" in the menu of the panel and a click on a row of the search or of "Your work", all three tried; two columns, fields on the right | `7-issue-page` |
| 6 | 5 People | half: one field finds persons and groups, and says so; everyone follows with the SDK, see above | `7-people` |
| 6 | 6 Measured | done: 10,000 issues, 50 sprints, release build, two runs, see "Speed" | - |

## The issue, field by field

| In Jira's issue view | Here |
| --- | --- |
| Title, description, status, assignee changed in place | yes |
| Priority, labels, parent, sprint, story points, dates, versions, components, reporter, own fields | yes, under "Details" |
| Original and remaining estimate, time logged | yes |
| Attachments, subtasks with progress, linked issues, goals | yes |
| Watch, vote, share, clone, move, convert, archive, delete, flag | yes; sharing is copying the address |
| Comments, history, work log, all as one stream | yes, newest or oldest first, remembered; changes of one minute stand in one sentence in their order |
| Restrict the issue or a comment | yes |
| Key `m` to comment, `[` to fold | no, the page cannot open a `RichText` (core) |
| A new label typed into the field | yes, in its own line; not inside the choice (core) |
| Change the status of a subtask in the list | yes, `page/page.test.ts`, B |
| Previous and next on the full page | no; with `j` and `k` beside a list |
| Development, automation runs on the issue, pinned fields | no |

## What a strict reviewer who prefers Jira would say

| Complaint | Answer |
| --- | --- |
| I am a member, not an administrator, and the backlog says "No access" | fixed in this round, see the top |
| My subtasks stand twice, in the issue and as rows of the backlog | fixed in this round |
| I cannot type into the cells of the time sheet | true, one click opens a line with the days; the cell waits for the core |
| The empty description and the comment do not look like fields | true, waits for the core |
| I cannot draw my workflow | true, `Graph` comes with the next SDK |
| `status was` over a large project takes longer than it should | 83 to 92 ms now, single calls up to 103 |
| At tablet width an open issue pushes the list away | true, waits for the core |
| A query does not fit into its field | the full query stands below; the field waits for the core |
| All pages of a project have the same title in the browser tab | true, announced for the next SDK |
| No tool shows commits, no form takes requests from outside, no webhook | true, stage 5, needs the http client and secrets |

## What each role can do, tried on the real server

Every main action was sent as a member and as a viewer, not only the pages opened.

| Action | Member | Viewer |
| --- | --- | --- |
| Create, edit, move, rank, comment, link, subtask, log work, change many | works | refused with the reason "read-only"; changing many answers without an error and changes nothing |
| Watch, vote, save a filter, star, export | works | works |
| New sprint | works | refused |
| Start a sprint, archive, delete, members, rules | refused with the reason, unless the project allows it | refused |
| Link to an issue one may not see | "Unknown issue." | refused |

## Next, worst first

1. With the next SDK: drawn workflow, entry in the column, dots, then stage 5 (web requests, development links, forms, webhooks).
2. Fewer host calls for the people of a project; single calls of `was` below 100 ms.
3. Listen to a screen reader.
