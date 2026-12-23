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
| Archive an issue | 1 | missing | stage 3 |
| Board: columns, limits, swimlanes, card fields, quick filters | 3 | done | `tests/boards.rs`, B |
| Several boards, boards over projects | 2 | done | `tests/boards.rs`, B |
| Card colours, days in column | 1 | missing | core |
| Backlog: create, start, change, complete, delete sprints | 3 | done | `tests/screens.rs`, B |
| Backlog: move to a sprint, to the top, to the bottom | 3 | partly | picker and layout "Plan", B; dragging in the list needs the core |
| Backlog: several sprints at once, capacity | 2 | done | `tests/domain.rs`; the board shows all running sprints or one |
| Backlog: epic and version panel | 1 | partly | filter by epic; no filter by version |
| Issue list with columns, sorting, grouping, pages | 3 | done | `page/page.test.ts`, B |
| Query language with suggestions, saved and shared filters, export | 3 | done | `tests/queries.rs`, `surfaces.rs` |
| Query functions, `was`, `changed` with who and when, own fields compared and sorted | 2 | done | `tests/queries.rs`; no `membersOf`, the directory does not name the members of a group |
| Bulk change: status, sprint, assignee, priority, version, label, delete | 2 | done | `tests/workflow.rs`, B; 1000 at a time in the backlog, 200 per page of the list, as many as Jira |
| Roadmap with dates | 2 | partly | months as a board; bars and dependencies need the core |
| Releases with progress | 2 | done | `tests/workflow.rs` |
| Burndown, velocity, flow, throughput | 2 | partly | right numbers, `tests/workflow.rs`; shown as tables with bars, a chart needs the core |
| Burnup, sprint report, cycle time, time in status, workload, time tracking | 2 | partly | right numbers, `tests/workflow.rs`, B; shown as tables with bars, no control chart. The bars in a sprint count changes after the start by the name of the sprint, so renaming a running sprint loses them |
| Epic report and version report as reports | 1 | missing | their progress is on the roadmap and in the releases |
| Dashboard with gadgets | 2 | partly | `tests/surfaces.rs`; no sharing, few gadgets |
| Notifications, reminders | 3 | done | `tests/surfaces.rs`, `agenda` |
| Rules (automation) | 2 | done | `tests/automation.rs`, `tests/surfaces.rs`, B: created, moved, field changed, commented, every day; conditions in the search language; “otherwise”; branches to parent, subtasks and linked issues; twelve actions; words filled in; templates; on and off; log. Rules do not set off other rules. Missing: triggers for sprints and releases, web requests (waits for the http client) |
| Workflow: statuses, allowed steps, conditions | 2 | done | `tests/workflow.rs`, B: per step who may take it, what it needs first (eleven fields, own fields, logged work, everything below done) and who gets the issue afterwards; more afterwards with rules. Missing: a picture of the workflow, one workflow per type; creating an issue directly in a status does not ask for the needed fields |
| Issue types, own fields, components | 1 | done | `tests/domain.rs`; the same for every type |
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
| work | 61 | 99 | 32 |
| board | 52 | 57 | 32 |
| backlog | 87 | 106 | 131 |
| issues | 77 | 96 | 27 |
| issues text | 112 | 120 | 27 |
| issues query | 70 | 76 | 27 |
| panel | 87 | 90 | 35 |
| issue | 90 | 115 | 7 |
| roadmap | 87 | 92 | 31 |
| releases | 44 | 47 | 3 |
| reports, slowest of ten kinds over 180 days: sprint report | 61 | 62 | 36 |
| reports, slowest single call: cumulative flow | 58 | 80 | 18 |
| settings | 62 | 92 | 5 |
| dashboard | 89 | 102 | 5 |
| search | 60 | 72 | 27 |
| directory | 30 | 33 | 4 |
| small board | 50 | 53 | 10 |

The list with a search text is over the limit of 100 ms: 112 ms in this series, 79 ms on its own; its statement takes about 30 ms, 50 ms of the request are in the database.

Queries, measured the same way with 30,000 status changes added:

| Query | Median ms | Slowest ms |
| --- | --- | --- |
| `status was "To Do"` | 87 | 181, the first call |
| `status was not Done before -1d` | 111 | 116 |
| `status changed to Done after -30d` | 49 | 53 |
| `assignee was currentUser()` | 58 | 60 |
| `text ~ ladder` | 66 | 69 |

`was` with a time is over the limit.

Not measured yet: actions, each on its own. In the browser an action with the new page behind it took 0.3 to 0.9 s by script, waits of the script included.

## Screens looked at

| Screen | 1440 light | 375 | Dark | Empty |
| --- | --- | --- | --- | --- |
| Backlog | yes | yes | yes | yes |
| Issue list | yes | yes | yes | no |
| Board | yes | no | no | text only by test |
| Board settings | yes | no | no | no |
| Issue | yes | yes | no | yes |
| Project settings | yes | no | no | no |
| Your work, roadmap, releases, reports, dashboard, search, directory | before the last changes | before the last changes | before the last changes | no |

768 px, loading and error states still have to be looked at for every screen.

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

1. All screens in all sizes and states.
2. Required fields and own fields per type.
3. Then stages 3 to 5 of the plan.
