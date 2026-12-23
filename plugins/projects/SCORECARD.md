# Scorecard: Projects against Jira

State of 2026-12-23. The yardstick is Jira as its public documentation describes it. A line counts only with a test (`tests/…`, `page/…`) or a use in the browser on a real server (**B**). Weight: 3 daily, 2 weekly, 1 seldom.

**Not finished.** Stage 1 is complete, stage 2 apart from what waits for the core, stage 3 mostly; stages 4 and 5 are open. The page has 99,800 of its 100,000 bytes, so every further screen waits for the first entry of `CORE-REQUESTS.md`.

## Daily and weekly work

| Function | Weight | State | Proof or what is missing |
| --- | --- | --- | --- |
| Create an issue in a dialog, "Create another" | 3 | done | B, `page/page.test.ts` |
| Create in a line at the end of a list or for a column | 3 | done | B; on a board the line stands above the columns (core) |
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
| Several boards, boards over projects | 2 | done | `tests/boards.rs`, B |
| Card colours, days in column | 1 | missing | core |
| Backlog: create, start, change, complete, delete sprints | 3 | done | `tests/screens.rs`, B |
| Backlog: move to a sprint, to the top, to the bottom | 3 | partly | picker and layout "Plan", B; dragging in the list needs the core |
| Backlog: several sprints at once, capacity | 2 | done | `tests/domain.rs`; the board shows all running sprints or one |
| Points per person in every sprint | 1 | done | B: one line under the name of the sprint |
| Project templates: Scrum, Kanban, bug tracking, simple tasks | 1 | done | `tests/templates.rs`, B: own types, statuses, columns; bugs start with a text to fill in |
| Backlog: epic and version panel | 1 | done | filters by epic and by version, `tests/gathered.rs`, B; no panel beside the list |
| Issue list with columns, sorting, grouping, pages | 3 | done | `page/page.test.ts`, B |
| Query language with suggestions, saved and shared filters, export | 3 | done | `tests/queries.rs`, `surfaces.rs` |
| Query functions, `was`, `changed` with who and when, own fields compared and sorted | 2 | done | `tests/queries.rs`; no `membersOf`, the directory does not name the members of a group |
| Bulk change: status, sprint, assignee, priority, version, label, order, archive, delete | 2 | done | `tests/workflow.rs`, B; 1000 at a time in the backlog, 200 per page of the list, as many as Jira |
| Roadmap with dates | 2 | partly | months as a board; bars and dependencies need the core |
| Releases with progress | 2 | done | `tests/workflow.rs` |
| Burndown, velocity, flow, throughput | 2 | partly | right numbers, `tests/workflow.rs`; shown as tables with bars, a chart needs the core |
| Burnup, sprint report, cycle time, time in status, workload, time tracking | 2 | partly | right numbers, `tests/workflow.rs`, B; shown as tables with bars, no control chart. |
| Epic report and version report | 1 | done | `tests/gathered.rs`, B: done and open issues, points, issues without an estimate, and the day it may be ready at the pace of the last 30 days; 64 and 30 ms with 10,000 issues |
| Dashboards with gadgets | 2 | done | `tests/dashboards.rs`, `tests/surfaces.rs`, B: several named dashboards, shared with people and groups (each sees only their own issues), gadgets edited and moved; list, count by one or two fields, created and resolved per week; also the progress of all running sprints; no wallboard |
| Notifications, reminders | 3 | done | `tests/surfaces.rs`, `agenda` |
| Rules (automation) | 2 | done | `tests/automation.rs`, `tests/surfaces.rs`, B: created, moved, field changed, commented, every day; conditions in the search language; “otherwise”; branches to parent, subtasks and linked issues; twelve actions; words filled in; templates; on and off; log. Rules do not set off other rules. Also when a sprint starts or is completed and when a version is released. Missing: web requests (waits for the http client) |
| Workflow: statuses, allowed steps, conditions | 2 | done | `tests/workflow.rs`, B: per step who may take it, what it needs first (eleven fields, own fields, logged work, everything below done) and who gets the issue afterwards; more afterwards with rules. Creating an issue directly in a status asks for the same. Missing: a picture of the workflow, one workflow per type |
| Issue types, own fields, components | 1 | done | `tests/domain.rs`, `tests/layout.rs`, B: every type has its needed fields, its hidden fields and a template for the description; needed fields appear in the dialog and cannot be emptied later. An import and a rule do not ask for them. |
| Roles viewer, member, administrator; groups | 2 | done | `tests/access.rs` |
| Import and export as CSV | 1 | done | `tests/surfaces.rs`: also takes a Jira export with its column names, people, status, epics and subtasks; rows changed on the way are listed. At most 1000 rows and 1 MiB per file |
| Rights per action | 1 | done | `tests/rights.rs`, B: per project the lowest role for commenting (also viewers), starting and completing sprints, archiving and deleting; foreign people and people without the right refused |
| Issues only some may see | 1 | missing | comments can be limited to a role, issues not |
| Shared settings for several projects | 1 | missing | |
| Roadmap over several projects, dependencies, team capacity, scenarios | 1 | missing | bars need the core |
| Notification rules per person | 1 | missing | fixed set of notices |
| Goals, time sheets | 1 | missing | time per issue only |
| Forms, service desk, development links, webhooks, issues from mail | 1 | missing | stage 5 |

## Effort of the main tasks

Clicks and keys, without typing the text. "Jira" is counted from its documentation; seconds could not be measured there because no Jira is at hand.

| Task | Here | Jira |
| --- | --- | --- |
| Create an issue | 2 clicks, or 1 click and Enter in a list | 2 clicks |
| Change the status on the issue | 2 clicks | 2 clicks |
| Start a sprint | 2 clicks | 3 clicks |
| Move an issue into a sprint | 2 clicks | 1 drag, **better there** |
| Change the status of several checked issues | 3 clicks after checking | about 8 clicks |
| Log work | 3 clicks | 2 to 3 clicks |
| Assign to me | key `i` | key `i` |
| Comment | 2 clicks today, see the fault in CORE-REQUESTS.md, then save | key `m`, then save, **better there** |

## Clearly better than Jira

1. An issue that moved to another project still answers to its old key, and anyone who may read both projects can put a board over all of them; no site administrator is needed.
2. Changing many issues takes 3 clicks instead of about 8.
3. A new project can start with an example that fills board, backlog, roadmap and reports, and is told apart by its label.
4. It runs on the own server, complete in German and English.

## Speed

Release build of a.cloud 2f877ebd without link-time optimisation, PostgreSQL 16 on the same machine (4 cores), project with 10,000 issues, 23 sprints and 10,000 comments. Measured as the full round trip of the page request in a browser on that machine, 6 calls each, so the server's share is lower.

| Page | Median ms | Slowest ms | KB |
| --- | --- | --- | --- |
| work | 33 | 42 | 37 |
| board | 32 | 36 | 36 |
| backlog | 53 | 58 | 144 |
| issues | 48 | 50 | 31 |
| issues text | 65 | 68 | 30 |
| issues query | 44 | 45 | 29 |
| panel | 50 | 54 | 45 |
| issue | 38 | 41 | 12 |
| roadmap | 35 | 36 | 33 |
| releases | 16 | 17 | 3 |
| reports, slowest of ten kinds over 180 days: sprint report (earlier run) | 61 | 62 | 36 |
| settings | 25 | 26 | 6 |
| dashboard | 49 | 49 | 5, over all 10,000 issues |
| search | 35 | 39 | 29 |
| directory | 19 | 19 | 4 |
| small board | 28 | 30 | 11 |

Every page stayed under 70 ms in every one of its six calls. Earlier runs on the same machine under more load were up to twice as slow, with the start page at 107 and the text search at 117 ms once.

Queries, measured the same way with 30,000 status changes added:

| Query | Median ms | Slowest ms |
| --- | --- | --- |
| `status was "To Do"` | 96 | 161, the first call |
| `status was not Done before -1d` | 109 | 116 |
| `status changed to Done after -30d` | 46 | 51 |
| `assignee was currentUser()` | 53 | 61 |
| `text ~ ladder` | 67 | 69 |

`was` with a time is over the limit when it reads all 40,000 changes and nearly every issue matches; the statement alone takes 43 ms.

Actions on the same project, 7 calls each, one rule switched on that hears the change of a priority:

| Action | Median ms | Slowest ms |
| --- | --- | --- |
| create an issue | 40 | 64 |
| edit the summary | 52 | 58 |
| edit the priority, a rule is queued | 51 | 65 |
| move to a status | 49 | 56 |
| rank before another | 46 | 51 |
| comment | 59 | 64 |
| log work | 50 | 52 |
| change 100 issues at once | 1965 | 2937 |

A change of many issues is sent in portions of 25 with a progress bar, about half a second each.

## Screens looked at

| Screen | 1440 light | 1440 dark | 768 | 375 light | 375 dark | Empty | Error |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Your work | yes | yes | light | yes | yes | no | - |
| Dashboard | yes | yes | light | yes | yes | by test | a gadget with a wrong query, by test |
| Search, issue list | yes | yes | light | yes | yes | yes | wrong query, yes |
| Board | yes | yes | light | yes | yes | yes | - |
| Backlog | yes | yes | light | yes | yes | yes | - |
| Issue | yes | yes | light | yes | yes | yes | refused step, not found |
| Roadmap | yes | yes | light | yes | yes | yes | - |
| Releases | yes | yes | light, dark | yes | yes | yes | - |
| Reports | yes | yes | light | yes | yes | yes | - |
| Settings, all eight parts | yes | details only | dark | yes | yes | yes | - |
| Board settings | yes | no | dark | yes | yes | - | - |

Loading, a lost connection and a failing server were tried on the project pages: a bar at the top while the old page stays usable, "No connection to the server" and "Something went wrong", and the page stays as it was.

Found this way and corrected: a wrong query named a position in a text nobody had typed; an empty project asked to change the filter; the button that deletes a status was cut off on the phone; the reason of a refused step was lost when it was taken with the key `s`; gadget buttons stood between title and content; on the phone the versions had lost their names; in finished rows everything but the title was struck through; an archived issue offered to write a comment; a long query could not be read. Open: at 768 px the summary in tables is cut short, that needs the core. An unknown address leads to "Go to my files" of the platform.

## Languages, keys, screen readers

Every text exists in both languages, and none is unused: `page/messages.test.ts`. Keys: `c`, `/`, `.`, `j`, `k`, `n`, `p`, `o`, `a`, `i`, `s`, `g h`, `g d`, `g p`. Tried in the browser: `j`, `s` with typing and Enter, `i`, `a`, `c` and Escape, `g d`, Tab to a row and Enter. On ten pages every button, field and link has a name and the headings are in order; no screen reader has been listened to.

## Answers to the first review

| Point | State |
| --- | --- |
| 1 Sorting and dragging in the backlog | promise removed, "Move" in every row and for checked rows; dragging waits for the core |
| 2 Empty sprint | cannot start; the empty board says what to do and leads to the backlog |
| 3 Create dialog | summary first, type loaded before it opens, "Create another"; Enter sends, Ctrl+Enter waits for the core |
| 4 Quick entry | done |
| 5 Checking rows | checkboxes in front; a range with shift waits for the core |
| 6 Issue page | status at the top, empty fields under "More fields"; colour and the last pixels of alignment wait for the core |
| 7 Settings | colours by name, deleting apart at the bottom |
| 8 Phone | summary and status only, the rest is hidden; the tab bar waits for the core |
| 9 Speed | measured, see above; the backlog went from 188 ms to the number above |
| 10 Example data | done, a choice when a project is created |

## What a strict reviewer who prefers Jira would say

| Complaint | Answer |
| --- | --- |
| I cannot drag an issue into a sprint in the backlog list | true, waits for the core; "Move", "Order" for many, and the planning board until then |
| Burndown and flow are tables, not charts | true, waits for the core |
| The roadmap has no bars and no dependencies | true, waits for the core |
| A query does not fit into its field | the full query stands below; the field waits for the core |
| All pages of a project have the same title in the browser tab | true, the title of the page is also its heading; asked of the core |
| Epics, components and boards explain themselves in sentences I never read | such hints are removed |
| Everybody with the member role may do the same | changed: rights per action |
| Versions have no name on my phone | changed |
| Finished rows strike the wrong words | changed |
| No tool shows commits, no form takes requests from outside, no webhook | true, stage 5, needs the http client and secrets |

## Next, worst first

1. Issues only some may see.
2. Then stages 3 to 5 of the plan.
