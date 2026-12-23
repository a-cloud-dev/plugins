# Scorecard: Projects against Jira

State of 2026-12-23. The yardstick is Jira as its public documentation describes it. A line counts only with a test (`tests/…`, `page/…`) or a use in the browser on a real server (**B**). Weight: 3 daily, 2 weekly, 1 seldom.

**Not finished.** Stage 1 is complete, stage 2 mostly; stages 3 to 5 are open.

## Daily and weekly work

| Function | Weight | State | Proof or what is missing |
| --- | --- | --- | --- |
| Create an issue in a dialog, "Create another" | 3 | done | B, `page/page.test.ts` |
| Create in a line at the end of a list or for a column | 3 | done | B; on a board the line stands above the columns (core) |
| Edit summary, description, assignee, priority, labels, points, dates, estimates, components, versions, own fields | 3 | done | `tests/domain.rs`, B |
| Change status by drag, by choice, by key | 3 | done | `tests/workflow.rs`, `page/page.test.ts`; key `s` without proof in the browser |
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
| Backlog: epic and version panel | 1 | done | filters by epic and by version, `tests/gathered.rs`, B; no panel beside the list |
| Issue list with columns, sorting, grouping, pages | 3 | done | `page/page.test.ts`, B |
| Query language with suggestions, saved and shared filters, export | 3 | done | `tests/queries.rs`, `surfaces.rs` |
| Query functions, `was`, `changed` with who and when, own fields compared and sorted | 2 | done | `tests/queries.rs`; no `membersOf`, the directory does not name the members of a group |
| Bulk change: status, sprint, assignee, priority, version, label, delete | 2 | done | `tests/workflow.rs`, B; 1000 at a time in the backlog, 200 per page of the list, as many as Jira |
| Roadmap with dates | 2 | partly | months as a board; bars and dependencies need the core |
| Releases with progress | 2 | done | `tests/workflow.rs` |
| Burndown, velocity, flow, throughput | 2 | partly | right numbers, `tests/workflow.rs`; shown as tables with bars, a chart needs the core |
| Burnup, sprint report, cycle time, time in status, workload, time tracking | 2 | partly | right numbers, `tests/workflow.rs`, B; shown as tables with bars, no control chart. |
| Epic report and version report | 1 | done | `tests/gathered.rs`, B: done and open issues, points, issues without an estimate, and the day it may be ready at the pace of the last 30 days; 64 and 30 ms with 10,000 issues |
| Dashboards with gadgets | 2 | done | `tests/dashboards.rs`, `tests/surfaces.rs`, B: several named dashboards, shared with people and groups (each sees only their own issues), gadgets edited and moved; list, count by one or two fields, created and resolved per week; no wallboard, no sprint gadget |
| Notifications, reminders | 3 | done | `tests/surfaces.rs`, `agenda` |
| Rules (automation) | 2 | done | `tests/automation.rs`, `tests/surfaces.rs`, B: created, moved, field changed, commented, every day; conditions in the search language; “otherwise”; branches to parent, subtasks and linked issues; twelve actions; words filled in; templates; on and off; log. Rules do not set off other rules. Also when a sprint starts or is completed and when a version is released. Missing: web requests (waits for the http client) |
| Workflow: statuses, allowed steps, conditions | 2 | done | `tests/workflow.rs`, B: per step who may take it, what it needs first (eleven fields, own fields, logged work, everything below done) and who gets the issue afterwards; more afterwards with rules. Creating an issue directly in a status asks for the same. Missing: a picture of the workflow, one workflow per type |
| Issue types, own fields, components | 1 | done | `tests/domain.rs`, `tests/layout.rs`, B: every type has its needed fields, its hidden fields and a template for the description; needed fields appear in the dialog and cannot be emptied later. An import and a rule do not ask for them. |
| Roles viewer, member, administrator; groups | 2 | done | `tests/access.rs`; no rights per action, no security levels |
| Import and export as CSV | 1 | done | `tests/surfaces.rs`: also takes a Jira export with its column names, people, status, epics and subtasks; rows changed on the way are listed. At most 1000 rows and 1 MiB per file |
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
| work | 60 | 107 | 34 |
| board | 60 | 66 | 33 |
| backlog | 85 | 99 | 136 |
| issues | 73 | 80 | 28 |
| issues text | 86 | 117 | 28 |
| issues query | 58 | 60 | 28 |
| panel | 75 | 78 | 37 |
| issue | 58 | 60 | 7 |
| roadmap | 49 | 51 | 32 |
| releases | 23 | 24 | 3 |
| reports, slowest of ten kinds over 180 days: sprint report | 61 | 62 | 36 |
| reports, slowest single call: cumulative flow | 58 | 80 | 18 |
| settings | 40 | 43 | 5 |
| dashboard | 68 | 76 | 4, over all 10,000 issues |
| search | 56 | 58 | 28 |
| directory | 34 | 38 | 4 |
| small board | 46 | 50 | 10 |

Every page is under 100 ms in the middle. The start page (107 ms) and the list with a search text (117 ms) were over it once in six calls. About 60 ms of a backlog request are spent in some 110 calls between plugin and platform, 40 ms in the database.

Queries, measured the same way with 30,000 status changes added:

| Query | Median ms | Slowest ms |
| --- | --- | --- |
| `status was "To Do"` | 87 | 181, the first call |
| `status was not Done before -1d` | 111 | 116 |
| `status changed to Done after -30d` | 49 | 53 |
| `assignee was currentUser()` | 58 | 60 |
| `text ~ ladder` | 66 | 69 |

`was` with a time is over the limit.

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

| Screen | 1440 light | 1440 dark | 768 light | 375 light | 375 dark | Empty | Error |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Your work | yes | yes | yes | before the last changes | before the last changes | no | - |
| Dashboard | yes | yes | yes | yes | yes | by test | a gadget with a wrong query, by test |
| Search, issue list | yes | yes | yes | yes | yes | yes | wrong query, yes |
| Board | yes | yes | yes | no | empty only | yes | no |
| Backlog | yes | yes | yes | yes | yes | yes | no |
| Issue | yes | yes | yes | yes | not found only | yes | refused step, not found |
| Roadmap, releases | yes | yes | yes | before the last changes | yes | yes | no |
| Reports | yes | yes | yes | yes | yes | yes | - |
| Settings, all eight parts | yes | details only | details only | workflow | yes | yes | no |
| Board settings | yes | no | no | no | no | no | no |

Found this way and corrected: a wrong query named a position in a text nobody had typed; an empty project asked to change the filter; the button that deletes a status was cut off on the phone; the reason of a refused step was lost when it was taken with the key `s`; gadget buttons stood between title and content. Open: at 768 px the summary in tables is cut short, that needs the core. An unknown address leads to "Go to my files" of the platform. Loading states have not been looked at.

## Languages, keys, screen readers

Every text exists in both languages, and none is unused: `page/messages.test.ts`. Keys: `c`, `/`, `.`, `j`, `k`, `n`, `p`, `o`, `a`, `i`, `s`, `g h`, `g d`, `g p`. No screen reader has been tried.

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

## Next, worst first

1. The gaps in the table of screens.
3. Then stages 3 to 5 of the plan.
