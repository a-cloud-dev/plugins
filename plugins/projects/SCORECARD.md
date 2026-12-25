# Scorecard: Projects against Jira

State of 2026-12-25. The yardstick is Jira, the real product, as its public documentation describes it. A row counts only with a test (`tests/…`, `page/…`) or a use in the browser on a real server (**B**). Weight: 3 daily, 2 weekly, 1 seldom.

**Not finished.** Of 73 functions 3 are better than in Jira, 62 equal, 6 worse and 2 missing. The built plugin has 5,779,394 bytes. Checked with SDK 8abe0cf and a.cloud 335dd949: `acloud-plugin check` and `build` are green, 326 tests of the server and 177 of the page pass.

**Found with the pair of the evening:** nobody may look people up while a job runs, so on the server a rule that wrote a comment, or asked for a person by name, stopped with "not allowed". The test kit let it pass until now. Projects remembers the names of the people its rules need; tried on the server (`tests/automation.rs`, B).

**Found with the SDK before:** notices and entries of the shared search named the issue as their subject, for which nobody holds a right, so nobody ever saw one. Now they name the project; as three other people the search finds an issue and a mention arrives (`tests/surfaces.rs`, B).

**The most serious fault so far was found and fixed in round 6:** members and viewers who are not administrators got "No access" on the backlog, the issue list and every open issue. The page asked for the shares of the project, which the server answers for administrators only; the test kit answers everybody, so every test was green. Now 18 pages were opened on the real server as a member and as a viewer: all open, only the settings are refused, and an issue with a security level is hidden from both (`tests/access.rs`, B). Since the pair 0.91.0 everybody who holds a right can be chosen at once, members of a group too; tried on the server with a group of two, who appear when the group is added and vanish with it (`tests/access.rs`, B).

## Function by function against Jira

The name in *italics* is the page of Jira's public documentation (support.atlassian.com, Jira Cloud) that describes the function. 35 pages were read for this table; where one names a row it is marked with °; the others were judged by their title and by general knowledge of Jira, so their verdict is less sure. No Jira was at hand to try. "Better", "equal" and "worse" are about ours. A missing part is always named.

### Create and work on an issue

| Function, page of the documentation | Weight | Ours | Proof, and what is missing |
| --- | --- | --- | --- |
| Create in a dialog, also several in a row. *Create a work item and a subtask* | 3 | equal | B, `page/page.test.ts`, `page/choice.test.ts`: also with files, a due date, points and, since 2026-12-24, every other field the type does not hide: start, estimate, components, both kinds of versions and own fields (`50-create-fields`); the message afterwards opens the issue |
| Create in a line of the backlog, a column, a day. *Create, edit, and delete work items on the board* | 3 | equal | `page/page.test.ts`, B: typed in the backlog, in a sprint, at the foot of a column, with the plus of a day. The card stood there after 246 ms and the line keeps the focus |
| Edit every field in place. *Create, edit, and delete work items on the board* | 3 | equal | `tests/domain.rs`, B |
| Change the status. *Transition an issue*° | 3 | equal | `tests/workflow.rs`, B: by drag, choice and key `s`; a step can ask for fields |
| Comment, edit, delete, mention. *Watch, share and comment on a Jira work item*° | 3 | equal | `tests/collaboration.rs`, `page/issue.test.ts`, B: answers below a comment, six reactions, their names stand in the menu (a hover text needs the core), key `m`. An answer never reaches more people than the comment it answers; `11-comments`. Jira offers every emoji |
| Restrict a comment to a role | 2 | equal | `tests/collaboration.rs`: not found by the search and not told to others |
| Watch, vote, share | 2 | equal | `tests/collaboration.rs`, B; sharing is copying the address, there too |
| Activity: comments, history, work log. *What are the different types of activity on an issue*° | 2 | equal | `tests/domain.rs`, B; also all in one stream. Runs of rules are in the log of the project, not on the issue |
| Attachments. *Add an attachment to a work item* | 2 | equal | `tests/collaboration.rs`, `page/issue.test.ts`, B: several files at once, from the computer or from the Drive (an own copy, tried on the server), as tiles or as a list, by date, name or size; `14-files`; all of up to 100 MB together in one download, opened with `unzip` on the server's own file |
| Links and subtasks. *Link work items* | 2 | equal | `tests/collaboration.rs`, B |
| Log time, estimates. *Log time on a work item* | 2 | better | `tests/workflow.rs`, `tests/ahead.rs`, B: with a time sheet for the week, which there needs an app |
| Clone. *Clone a work item*° | 2 | equal | `tests/relocation.rs`, B: subtasks, links, sprint, files and comments, each by choice. The files are own copies; comments the cloner may not read are left out; `12-clone` |
| Move, convert to a subtask and back | 2 | equal | `tests/relocation.rs`, B: one dialog; the old key keeps leading to the issue, as it does there. Stood here as better until 2026-12-24 |
| Flag. *Flag a work item* | 2 | equal | `tests/workflow.rs`; also a query |
| Archive and restore. *Archive a work item* | 1 | equal | `tests/archive.rs`, B |
| Who may see an issue. *View and change a work item's security level* | 1 | equal | `tests/secrecy.rs`, B as another person: hidden in lists, searches, counts, reports, links, calendar and summary |
| Development panel. *View development information for a work item* | 2 | equal | `tests/code.rs`, `tests/branches.rs`, `page/code.test.ts`, B with signed reports: branches, commits, pull requests, builds and deployments of GitHub, Gitea, Forgejo and GitLab stand on the issue with their state; the name for a branch is copied; `pullRequest = open AND build = failed` finds them; `43-development`. A deployment reaches every issue with a commit since the last one in the same environment, as `git log old..new` would list them, across merged branches and up to 200 issues; a failed one is counted again by the next, and an environment that is closed says so. Until 2026-12-25 only the issues of the last commit were reached, and the old deployment that GitHub calls inactive after each new one stood there as stopped although it was still running. A commit pushed before the project was connected is unknown. "Create branch" creates it without leaving the issue, with a name and a branch to start from, once an administrator of a.cloud entered an access key, as Jira needs an administrator to connect the service; without a key it opens the page of the repository as before (`62-create-branch`). Seen in a.cloud against an invented Gitea in the own network, with a refusal and a success; the addresses of GitHub and GitLab follow their documentation and were not tried against the real services |
| Smart links, connected pages. *Smart Links in Jira* | 1 | missing | a link is a link |

### Plan and follow

| Function, page of the documentation | Weight | Ours | Proof, and what is missing |
| --- | --- | --- | --- |
| Summary. *What is the summary view*° | 2 | equal | `tests/views.rs`, `page/calendar.test.ts`, B: completed, updated, created and due within 7 days, status, activity, workload, priorities, types, epics, components. Every number and every bar opens its list; filters by type, person, priority and label narrow all of it and go along into the list; with 10,000 issues and a label 70 ms (12 calls, slowest 86). The status is a ring with counts and shares, `31-summary-ring` |
| Calendar, week. *Schedule work in your calendar*°, *Manage work items in your calendar*° | 2 | equal | `tests/views.rs`, `page/calendar.test.ts`, B: dragged by mouse and by keys, created on a day, issues without a date beside it, sprints and releases, start of the week can be chosen. About five of seven days fit in 1440 px |
| Calendar, month. *What is the calendar*° | 2 | equal | `page/calendar.test.ts`, B: bars over days, dragged with the mouse and with Shift and the arrows; a day pressed or several days drawn open a line beside them, and the issue has these dates; overdue in red, sprints and releases too; at 768 px all seven days fit, on a phone a list by due date; `19-month`. A bar is stretched only with Shift, Alt and the arrows (core) |
| Backlog. *Use your scrum backlog* | 3 | equal | `tests/screens.rs`, `tests/planning.rs`, `page/columns.test.ts`, `25-backlog`, B: every sign in its place, one line per row beside an open issue from about 1100 px on, own rows on a phone; also with 1,500 rows; Jira stops at 5,000, ours at 1,500 (core) |
| Sprints: create, start, edit, several at once. *Enable parallel sprints* | 3 | equal | `tests/domain.rs`, B: two run side by side on one board; capacity of a sprint is in it |
| Complete a sprint into the backlog, another or a new one. *Complete a sprint*° | 3 | equal | `tests/views.rs`, `tests/upkeep.rs`, B: refused with the keys as long as finished issues have open subtasks, as there |
| Reopen a sprint. *Reopen a sprint*° | 1 | better | `tests/views.rs`, B: from the sprint report; the issues that were open come back by themselves, except from a running sprint |
| Points per person. *Understand backlog insights in company-managed spaces* | 1 | equal | `tests/planning.rs`, `page/advice.test.ts`, B: points per person in every sprint; the next sprint is compared with what the last five finished, and issues without points are named; `21-advice`; a planned sprint tells the shares of its types; `21-types` |
| Epics. *Manage epics in a scrum space* | 2 | equal | `tests/gathered.rs`, B: panel, filter, progress |
| Timeline. *What does the space timeline show?* | 2 | equal | `tests/planning.rs`, B: ends moved and dependencies drawn with the mouse; what is wrong is said in words. An issue without dates cannot be placed by dragging (core) |
| Plan over several projects. *What is the summary view of your plan?*, *What are capacity and velocity in your plan?* | 1 | worse | `tests/plans.rs`, `page/plan.test.ts`, `page/program.test.ts`, B: a summary with open, done, new, overdue and flagged issues of each project, the running sprints against their time and the next releases, 32 ms, with five projects and 25,000 issues 63 ms (`46-plan-summary`); capacity, trying out before saving; releases of all projects, those with one name together (`20-plan-releases`); a month over all projects to drag in (`20-plan-calendar`); sprints of all projects side by side, a card moves between them and tells what it waits for (`22-program`), without lines between the cards; scenarios are kept by name and compared by their end and by what starts too early (`23-scenarios`, `page/scenario.test.ts`, `tests/scenarios.rs`); a plan has a name and is shared with people and groups, who see only what is open to them (`24-plans`). "Suggest dates" plans by the order of the backlog, by what blocks an issue, by working days and by the pace of the last sprints, for the gaps or for everything, 10,000 issues in about 0.1 s, and only as a try (`page/schedule.test.ts`, `26-suggest`). Teams plan as a unit: people and a pace, a field on each issue, `team = ...` in the search, weeks measured by the pace, the work of each team on the time line, and "Suggest dates" lets teams work side by side, each at its own pace (`tests/teams.rs`, `page/teams.test.ts`, `28-teams`, `28-teams-phone`). Missing: lines between the cards of the sprints (core) |
| Releases. *Release a version*°, *Check the progress of a version*° | 2 | equal | `tests/releases.rs`, `page/release-page.test.ts`, `tests/workflow.rs`, `tests/upkeep.rs`, B: releasing asks for the day and moves open issues to another release (this stood here since the first score card without being built, and was built on 2026-12-24); a page per release with what is open, done and slipped out, warnings about open pull requests and failed builds, and notes to copy; 76 ms with 1,162 issues; `44-release`, `45-release-notes`; a driver, and people who approve or decline and are asked by a notice; `12-approval`. Related pages stand as links on the release (`tests/web_links.rs`) |
| Components. *Configure Jira components*°, *View a space's components*° | 1 | equal | `tests/upkeep.rs`, `tests/views.rs`, B: description, lead, and the lead gets new issues without an assignee; everybody sees them on the summary with their open issues, a click lists them; `12-components` |
| Goals. *Link work to goals on a work item* | 1 | equal | `tests/ahead.rs`, `page/ahead.test.ts`, B |

### Boards

| Function, page of the documentation | Weight | Ours | Proof, and what is missing |
| --- | --- | --- | --- |
| Board with columns and limits. *Use active sprints*°, *Configure columns* | 3 | equal | `tests/boards.rs`, B: with the new pair a card falls anywhere into an empty column |
| Swimlanes, card fields, quick filters. *Configure swimlanes*, *Configure custom filters* | 2 | equal | `tests/boards.rs`, `tests/own_fields.rs`, `page/fields.test.ts`, B: a card shows thirteen fields at choice and up to three own ones, as in Jira (`59-card-own-field`), 4 ms more over 10,000 issues; a field that gets a new name keeps its place. Until 2026-12-25 no own field could be shown, and two quick choices in one list overwrote each other: the second was made from the state before the first. Now the newest is always sent last, in the fields of an issue too |
| Filter by person, type, epic, label. *Filter work items* | 3 | equal | `page/choice.test.ts`, B: faces above the board, the backlog and the calendar, several at once, the address keeps them; `19-faces` |
| Boards over projects. *Create a board based on filters* | 2 | equal | `tests/boards.rs`, B |
| Days in column. *Customize cards* | 1 | equal | `tests/boards.rs`, B: dots, at most ten, with the days as their name |
| Card colours. *Customize cards* | 1 | equal | `tests/boards.rs`, `page/choice.test.ts`, B, `12-colours`: by type, priority, person or own queries with ten colours. A dot instead of a strip |
| Up to 5,000 issues. *Issue limits in company-managed projects*° | 1 | worse | `tests/large_boards.rs`, B: 2,000 on a board, the most a `Board` of the kit takes, then a note asks to filter; first card after 1.5 s, an issue opens beside it after about 0.5 s (1.4 s before 3.6.1, `page/board.test.ts`: only the panel is loaded, 5 KB instead of 582 KB), half of it the server, which still works out the whole board; with very long titles fewer, so that the answer stays below 1 MB. The interface for other programs answers with 1,000 |

### Find and change many

| Function, page of the documentation | Weight | Ours | Proof, and what is missing |
| --- | --- | --- | --- |
| Search in words. *Search and find your issues*° | 3 | equal | `tests/queries.rs`, `tests/views.rs`, `page/work.test.ts`, B: over all projects with groups, columns, order, cells edited in place, an issue beside the list and many changed at once; a status is changed by its name in every project; `32-search-across` |
| Query language, `was`, `changed`. *JQL fields*, *What is advanced search in Jira Cloud?* | 3 | worse | `tests/queries.rs`, `tests/jql.rs`, `page/choice.test.ts`, B: menus for status, type, assignee, priority and labels write the query, whoever wants to writes it; suggests fields and values. On 2026-12-24, 117 queries written from the documentation of JQL were tried: 46 were refused, now 5 (`projectType`, `environment`, an empty rank, and `updatedBy` with a function in it, which the documentation does not list either). `environment` works as soon as a project has a field of that name, with `~`, `is EMPTY` and its opposite (`tests/jql.rs`); Jira has that field from the start. New: links by kind, children, estimates, logged time, votes, last viewed, filters in filters, versions, components and projects by function. Two gave wrong answers without a word and are mended: `-30m` meant months instead of minutes, and `unreleasedVersions(WEB)` ignored its project. The slowest over 10,000 issues took 79 ms (median of 8). No `membersOf`: the directory does not name the members of a group |
| Saved and shared filters. *Save your search as a filter* | 2 | equal | `tests/surfaces.rs`, B |
| Name the versions a bug was found in. *Manage versions*, "Affects versions" | 2 | equal | `tests/affected.rs`, `page/issue.test.ts`, B: apart from the version that repairs it, searched with `affectedVersion`, kept on copying and moving, hidden while empty where a type says so, brought by an export of Jira; a search over 10,000 issues took 61 to 85 ms in 8 tries; `49-resolution`. This line was missing here until 2026-12-24 |
| Say how an issue ended. *JQL fields*, "Resolution" | 2 | equal | `tests/affected.rs`, `page/issue.test.ts`, B: done, will not be done, duplicate, cannot be reproduced; chosen on a finished issue, kept from one finished status to the next, gone when it is opened again, brought by an export of Jira with its own words; `49-resolution`. Until 2026-12-24 every finished issue simply said "Done". There an administrator can write further resolutions, here the four are fixed |
| Be told about a filter regularly. *Manage filters* | 1 | equal | `tests/subscriptions.rs`, `page/work.test.ts`, B: whoever sees a saved filter chooses days of the week and gets a notice in the morning with how many issues it finds and how many of them are new, counted only over what this person may see; it ends when the share ends; `48-subscribe`. Tried on the real server with 1,167 issues. This line was missing here until 2026-12-24. There it is a mail with the first 200 issues at any interval, here a notice that opens the list |
| List with columns, sorting, groups. *What is the list?* | 3 | worse | `page/page.test.ts`, `page/calendar.test.ts`, B: "Edit in place" makes fields of summary, points, due date and labels; `19-list`. Since 2026-12-25 every own field can be a column and be sorted by, and so can reporter, sprint, components, versions, team, start and created; what somebody chose is never dropped, the table scrolls sideways (`page/fields.test.ts`, `tests/own_fields.rs`, `58-list-own-columns`). Until then there were ten fixed columns, and this line did not say so. Own fields for text, numbers, dates and addresses are typed into the cell (`page/fields.test.ts`), choices and people beside the list. Status, assignee and priority are changed in the bar of the checked issues or beside the list, not in the cell: a cell has no choices (core) |
| Colour rows by a rule. *What are format rules*° | 1 | missing | core |
| Change many at once. *Edit multiple issues*° | 2 | equal | `tests/workflow.rs`, `tests/views.rs`, `page/upkeep.test.ts`, B: three clicks for one field; several fields and every own field in one dialog, up to 1,000 issues; `12-fields`; also the resolution and the versions a bug was found in (`tests/affected.rs`). An issue that is refused stays as it was and the first reason is said; until 2026-12-24 a part of the change stayed |
| Move many, change their type. *Move multiple work items*°, *Change the issue type for multiple issues*° | 2 | better | `tests/views.rs`, B: one dialog; type, status, components and releases are found by name. Jira asks for each in a wizard |
| Watch many. *Watch multiple work items*° | 1 | equal | `tests/views.rs`, B |
| Export. *Export search results*° | 1 | equal | `tests/surfaces.rs`, `tests/whole.rs`, `page/page.test.ts`, B: a workbook for Excel with real dates and numbers, a fixed head and filters, opened with LibreOffice and openpyxl, and CSV; up to 5,000 issues, 2.1 s, and the page says when there are more. A CSV with all fields, 5,000 issues in 1.9 s: descriptions, comments, logged time, versions, components, sprint, links and own fields, in the columns of Jira; read into an empty project here it gives the same issues back (`tests/whole.rs`), into Jira itself it was not tried. Until 2026-12-24 this line said equal although there were ten columns. Left out, and the page says so: files, and comments for certain roles, since they would be open to all after an import. No Word, no XML |
| Import. *Import data to Jira using a CSV file* | 1 | equal | `tests/surfaces.rs`, `page/import.test.ts`, B: also reads an export of Jira; up to 5,000 rows per file in pieces of 200 with a bar, 5,000 in 29 s on the server, can be stopped and goes on after a fault; `18-import`. Until today 500 rows failed on the real server, which the test kit did not show. The CSV of GitLab, Linear and Asana, the JSON of a Trello board and `gh issue list --json` fit as they are: lists become statuses with columns if an administrator wants it, Markdown becomes formatted text, subtasks find their parents (`tests/imports.rs`, `29-import-trello`: 300 cards in 1.3 s). An export of Jira also keeps its numbers where they are free, dates, reporter, sprints with their velocity, components, versions, estimates, logged time, links, chosen own fields and the markup of its texts; people with other names are matched by hand (`tests/moving.rs`, `40-move-from-jira`: 1,000 issues in 5.9 s, 5,000 in 32 s). The files were made by hand after the public documentation, no real export was at hand; the headings of Asana are from general knowledge. Comments come along with day and name in their first line, written in the name of whoever imports. The columns are recognised, German names too, and can be chosen by hand with the first entry beside them (`30-import-columns`). No files, only the first person of a card. People are matched by name or by their confirmed address (`tests/addresses.rs`), which also finds members to add and works in a search as `assignee = "address"` |
| Keys. *Use keyboard shortcuts*° | 2 | equal | `tests/quiet.rs`, `page/work.test.ts`, B: `c`, `/`, `j`, `k`, `n`, `p`, `o`, `a`, `i`, `s` and more; `?` lists those of the page, `.` the commands; each person turns the single keys off under "Your work" |

### Reports and overview

| Function, page of the documentation | Weight | Ours | Proof, and what is missing |
| --- | --- | --- | --- |
| Burndown, burnup, velocity. *View and understand the burndown chart* | 2 | equal | right numbers, `tests/workflow.rs`, B: the line falls in steps, with the ideal line and how far behind it the sprint is today; `31-burndown-steps` |
| Sprint report. *View and understand the sprint report* | 2 | equal | `tests/workflow.rs`, B |
| Cycle time, flow. *View and understand the control chart* | 2 | equal | `tests/workflow.rs`, `page/page.test.ts`, B: cycle time with a rolling average, time in status, flow, throughput |
| Epic and version report. *View and understand the epic report* | 1 | equal | `tests/gathered.rs`, B: with the day it may be ready |
| Epic and release burndown. *View and understand the epic burndown report*°, *What is the release burndown report*° | 1 | equal | `tests/upkeep.rs`, B: per sprint what was done and what was left, in the report of the epic and of the release; 68 ms with 10,000 issues, slowest 86; `8-epic-burndown` |
| Working days. *Configure working days*° | 2 | equal | `tests/upkeep.rs`, `src/project/workdays.rs`, B: days of the week and single holidays; the ideal line stays level on them, cycle and lead time leave them out. Per project instead of per board |
| Dashboards, wallboard. *Create and manage dashboards*, *Set up a wallboard* | 2 | equal | `tests/dashboards.rs`, `tests/gadgets.rs`, `page/ahead.test.ts`, `page/choice.test.ts`, B: shared, each sees only their own issues. Thirteen kinds of gadget: list, count as bars or as a ring (by status, priority, person, type, project, sprint, label, component or version), count by two fields, created and resolved, sprint progress, burndown, releases ahead, what happened last, age of open issues, time to resolve, time in status, text; `15-gadgets`, `34-rings-on-a-dashboard`, `47-time-in-status` (four gadgets, one over 10,000 issues: 67 ms). Every part of a chart leads to its issues. Of the gadgets of Jira Cloud missing: calendar and bubble chart, which wait for elements |
| Own work. *What is the For you page*° | 3 | equal | `tests/waiting.rs`, `page/upkeep.test.ts`, B as another person: comments waiting for an answer, overdue and due within 7 days, assigned, recently viewed; `8-your-work`. Releases that wait for the approval of this person stand on top and are answered there (`tests/releases.rs`); this line said there were no approvals here, although releases have had them. The page takes 55 to 67 ms (median of 20), 92 before the rows were read once instead of three times |
| Notices and quiet kinds. *Customize notifications in team-managed spaces* | 3 | equal | `tests/surfaces.rs`, `tests/quiet.rs`, B |

### Set up

| Function, page of the documentation | Weight | Ours | Proof, and what is missing |
| --- | --- | --- | --- |
| Workflow per type with conditions. *What are the different workflow rule types?* | 2 | equal | `tests/upkeep.rs`, `page/upkeep.test.ts`, `tests/workflow.rs`, `tests/workflow_types.rs`, B: as a drawing, moved and joined by mouse and keys, and as a table; a status that goes hands its issues and rules to another. A step admits everybody, the assignee, the reporter, chosen people or administrators, but not the reporter, the assignee or whoever took the last step; it can ask for a search query to fit, so for a value, a date or an earlier status, with a text of its own; and afterwards it changes fields, comments, links or tells people, in one piece with the step (`tests/steps.rs`, `page/rules.test.ts`); `9-workflow`, `37-delete-a-status`, `52-step-conditions`. Since 2026-12-25 summary, description and own fields for text or addresses can have to follow a regular expression, with a text of its own, up to five per step; a project that takes over the settings gets them with its own fields (`tests/steps.rs`, `61-step-pattern`). Not there: copying a field into another one beyond text, a web request from the step itself (a rule sends it), roles of our own, and components or versions in the steps of a project that takes over the settings |
| Types, own fields, needed and hidden fields. *Configure field layout in the work item* | 1 | equal | `tests/domain.rs`, `tests/layout.rs`, `tests/own_fields.rs`, `page/fields.test.ts`, B: eleven kinds, since 2026-12-24 also paragraph, date and time, web address, several people and a choice whose second list depends on the first (`57-dependent-choice`): `Part = Engine` finds everything below it too, `cascadeOption(Engine, Pump)` is read as in Jira, an import takes `Engine -> Pump`, and a question of a form can depend on the first choice (`tests/forms.rs`); a field and its options are renamed, sorted and removed, and issues, start values, forms, rules and projects with the same settings follow (`53-edit-a-field`); a choice takes only its options, and the history names the field and both values. Until then a field could only be added and deleted. A number has a unit, money with its cents: `1.249,50 €` on the card and in the list (`60-number-with-unit`) |
| Default values per type | 1 | equal | `tests/layout.rs`, `page/ahead.test.ts`, B |
| Automation. *Add rules to your team-managed board*, *Jira automation triggers*, *Jira automation actions* | 2 | equal | `tests/automation.rs`, `tests/rule_actions.rs`, `tests/reach.rs`, `tests/code.rs`, `tests/web_requests.rs`, `tests/rule_calls.rs`, `tests/rule_once.rs`, `page/rules.test.ts`, `page/settings.test.ts`, B: twenty-six events, among them a sprint or a version that is created, a link made or removed, a file, a move from another project, logged time, every hour, chosen days at a chosen hour in the time zone of the author (`54-rule-at-an-hour`), a call from another service with an address and a secret of its own, and a start by hand from the menu of an issue; a rule listens to several of the seventeen events that happen to one issue; branches, otherwise; twenty-nine actions: every field, own fields, link, create, clone, log time, watch, archive, delete (the log still names the issue), a web request with headers; twenty-one words filled in, also the person who started it, and texts that count issues, list up to twenty of them, shift a day and calculate, over the issues of the project that everybody in it may see (`tests/rule_texts.rs`); log, rules over several projects, how many issues a condition fits, run now, copy; `16-rules`, `38-run-a-rule-now`, `51-rule-in-the-menu`; a step that runs once for the whole run and needs no issue: every Monday one issue, one web request or one notice for a release (`56-rule-that-runs-once`; until 2026-12-24 a release with 40 issues sent 40 requests). Missing beside Jira: times between the hours |
| Roles and rights. *Add users and agents to space roles in your space* | 2 | equal | `tests/access.rs`, `tests/rights.rs`, B |
| Shared settings for several projects. *Use custom space templates* | 1 | equal | `tests/shared_settings.rs`, B |
| Templates. *What are the space templates?* | 1 | equal | `tests/templates.rs`, `page/work.test.ts`, B, `64-templates`: seventy-three in nine areas, from Scrum to hiring, production and donations, each with its own types, statuses, questions in the description and examples in the language of the page. What was compared stands below under "Templates beside those of Jira" |
| Forms, requests from outside. *What are forms and what can they do?* | 2 | worse | `tests/forms.rs`, `page/forms.test.ts`, B: own wording, required answers, own fields, order, label, files, questions that depend on an answer; somebody without access hands in, sees how it is doing and nothing else; `17-forms`, `17-forms-question`. Nobody without an account |
| Shortcuts of a project. *Add, edit, or delete a shortcut*° | 1 | equal | `tests/web_links.rs`, `page/issue.test.ts`, B: administrators add, change and remove them, everybody finds them on the summary; `20-shortcuts`. There they stand in the side bar of the project |
| Chat, mail, calendar of others. *Get Jira notifications in Slack* | 1 | worse | `tests/web_requests.rs`: a rule writes into any chat that takes a web request. Nothing comes back from there, and no mail comes in |
| Webhooks, coding tools. *Integrate your work items and development tools* | 1 | equal | `tests/code.rs`, `tests/web_requests.rs`, B: one address per project with its own secret, made anew and taken back by its administrators; a wrong key gets 401; rules send to servers an administrator entered, tried four times, what fails stands in the log |

## What the open lines wait for

| Line | Waits for |
| --- | --- |
| List, choices in a cell (3) | element: `Table` |
| Query, `membersOf` (3) | platform: members of a group |
| Forms without an account (2) | platform: pages without sign-in |
| Colour rows by a rule (1) | element: `Table` |
| Smart links (1) | platform: things |
| Chat and mail (1) | platform: things, mail in |
| 5,000 on a board (1) | platform: a `Board` takes 2,000 cards; an answer of more than 1 MB |
| Plan, lines between the cards of the sprints (1) | element: `Board` |
| Points per person, export, files in an import, templates (1) | us |

## Effort of the main tasks

Clicks and keys, without typing the text. "Jira" is counted from its documentation; seconds could not be measured there because no Jira is at hand.

| Task | Here | Jira |
| --- | --- | --- |
| Create an issue | 2 clicks, or 1 click and Enter in a list | 2 clicks |
| Change the status on the issue | 2 clicks | 2 clicks |
| Start a sprint | 2 clicks | 3 clicks |
| Move an issue into a sprint | 1 drag, or 2 clicks | 1 drag |
| Move several checked issues to another project | 4 clicks | a wizard with four pages, about 8 clicks |
| Give an issue a day | 1 drag in the week or the month | 1 drag |
| Reopen a sprint | 2 clicks on the sprint report | 3 clicks |
| Change the status of several checked issues | 3 clicks after checking | about 8 clicks |
| Log work | 3 clicks; in the time sheet 1 click into the day, a time and Enter | 2 to 3 clicks |
| Assign to me | key `i` | key `i` |
| Comment | key `m` or 1 click, `mod+enter` sends | key `m`, `mod+enter` sends |
| Change priority, sprint, labels or points | field in sight | field in sight |
| See which issue starts too early | 0, it is written below the plan | open the warnings of the plan |

## Clearly better than Jira

1. A sprint that is reopened gets its open issues back by itself; there, what went to the backlog has to be put back by hand.
2. Changing many issues takes 3 clicks instead of about 8.
3. The plan says in words what is wrong and by how many days, and which issues have no dates.
4. Plan over several projects, goals, time sheets and security levels are part of it, not of a dearer edition or an extra app.
5. Without a project the first button makes one, "Start with example issues" fills the form: three clicks to a full board. A new project can start with an example that fills board, backlog, roadmap and reports, and is told apart by its label.
6. It runs on the own server, complete in German and English.

## Templates beside those of Jira

The public page of Jira was read again on 2026-12-25. It names no number, says "dozens" and shows 70 names before the text that could be read breaks off, so there may be more. Every one of the 70 has a counterpart here:

| Their names, by kind of work | Ours |
| --- | --- |
| Scrum, sprint and product backlog, sprint review, agile plan and roadmap, agentic engineering (9) | Scrum, with the roadmap and the reports every project has |
| Kanban, project board, workflow, task and project lists, tracking, project management (10) | Kanban, simple tasks, own work |
| Timeline, schedule, Gantt, annual and top-level planning, portfolio, cross-team, breakdowns, status report (12) | milestones, and the roadmap, the calendar and the plan over several projects |
| Bugs, issue log and tracker, acceptance test, requirements, DevOps (7) | faults, testing, requirements, operations and delivery (new) |
| Product strategy, development, launch, go to market (4) | product strategy (new), launch, ideas |
| Content, editorial and social calendar, campaigns, mail, SEO and content audit, assets, web design (12) | content, social media, campaigns, newsletters, audit, design, website |
| Sales, leads, tenders, procurement (4) | sales, tenders, purchasing |
| Hiring, new colleagues, appraisals (3) | the same three |
| Expenses, budget, closing the month (3) | the same three |
| Approvals, house rules, infringements, process control (4) | approvals, policies, rights, inspections (new) |
| Events, run of show, construction, punch list, production (6) | events, rundown, construction, snags, production (new) |

Ours without a counterpart among those 70 are for example data protection, trips, returns, time off, partnerships, donations, film and a club. Where Jira has a template of its own for a view, such as a Gantt chart, ours is a page of every project instead of a choice at the start.

## Speed with much data, before the core gets faster

Projects 3.6.3 on 0.93.1 (server 335dd949, release build), PostgreSQL 16 on the same machine with 4 cores, 2026-12-25. The large project holds 10,010 issues, all projects 28,000 with 60,000 changes and 17,000 comments. Each page was fetched 20 times in Chromium as somebody who may see everything. "Sent" is the compressed answer; the invented titles repeat, real ones shrink less. "Calls" are the requests of a page opened anew. "Queries" are those of Projects and all of the server, counted once in the log of PostgreSQL.

| Page | Data | Median ms | Slowest ms | Sent KB | Calls | Queries |
| --- | --- | --- | --- | --- | --- | --- |
| Your work | 28,000 issues in 28 projects | 65 | 73 | 6 | 5 | 12 of 149 |
| Summary | 10,010 issues | 91 | 104 | 3 | 9 | 12 of 192 |
| Board (sprint) | 10,010 issues | 49 | 62 | 5 | 5 | 8 of 116 |
| Board, 2,000 cards | 2,000 of 5,654 issues | 187 | 207 | 22 | 5 | 12 of 137 |
| Backlog | 10,010 issues | 89 | 111 | 9 | 5 | 10 of 176 |
| Roadmap | 10,010 issues | 75 | 95 | 18 | 5 | 10 of 156 |
| Calendar, month | 10,010 issues | 86 | 98 | 15 | 5 | 10 of 132 |
| List | 10,010 issues | 76 | 87 | 4 | 6 | 8 of 142 |
| List, a word | 10,010 issues | 111 | 126 | 4 | 6 | 8 of 142 |
| List, a query | 10,010 issues | 78 | 93 | 5 | 6 | 8 of 195 |
| List, `was` | 10,010 issues | 183 | 226 | 5 | 6 | 10 of 156 |
| Search, all projects | 28,000 issues | 124 | 183 | 4 | 6 | 9 of 131 |
| Issue | 10,010 issues | 65 | 72 | 4 | 6 | 23 of 184 |
| Issue beside the board | 10,010 issues | 79 | 94 | 7 | 6 | 26 of 221 |
| Releases | 10,010 issues | 37 | 54 | 2 | 5 | 7 of 129 |
| Reports | 10,010 issues | 47 | 57 | 4 | 5 | 10 of 151 |
| Settings | 10,010 issues | 50 | 54 | 3 | 5 | 13 of 179 |
| Dashboard | 28,000 issues | 91 | 98 | 4 | 5 | 18 of 251 |
| Plan | 10,059 issues in 4 projects | 98 | 124 | 19 | 5 | 16 of 186 |
| Plan, teams | 10,010 issues | 101 | 118 | 19 | 5 | 16 of 192 |
| Plan, program | 10,010 issues | 66 | 77 | 8 | 5 | 11 of 146 |
| Time sheet | 28,000 issues | 80 | 114 | 2 | 5 | 6 of 131 |
| Goals | few | 31 | 40 | 2 | 5 | 6 of 128 |
| All projects | 28 projects | 61 | 73 | 2 | 5 | 6 of 98 |

**Mended at once:** the board with 2,000 cards took 302 ms and now takes 187; about a tenth of that is the second run, which was faster on every page. It built every card with all its fields, copied it and then threw the empty ones away, and asked for the age of cards that do not show it. The page of an issue read its project, the issue and its files twice.

**Left over 100 ms:** the board with 2,000 cards, a word in the text (it reads every description, an index is in `CORE-REQUESTS.md`), the same over all projects, `was` (it reads the history of the whole project) and, by one, the plan of teams. About nine of ten queries of every page are not of Projects, see `CORE-REQUESTS.md`.

## Speed

Release build of a.cloud a2f98fe7, PostgreSQL 16 on the same machine (4 cores), project with 10,000 issues, 50 sprints and 10,000 comments. Measured on 2026-12-23 with `fetch` in a browser on that machine as the full round trip of the page request, 20 calls each on a warm and otherwise idle server, two runs one after the other. **Every page is under 100 ms, the slowest 90th percentile is 81 ms.** On the same day a busy machine gave up to 112 ms for the plan and 104 ms for the backlog.

| Page | Median ms, first run | 90th percentile | Median ms, second run | 90th percentile | KB |
| --- | --- | --- | --- | --- | --- |
| work | 35 | 38 | 37 | 38 | 43 |
| board | 23 | 26 | 24 | 26 | 41 |
| backlog, first 100 rows and all sprints | 50 | 52 | 53 | 54 | 78 |
| backlog, search for a word | 57 | 59 | 59 | 60 | 78 |
| issues | 39 | 41 | 40 | 42 | 34 |
| issues, text search | 62 | 63 | 64 | 65 | 32 |
| issues, query | 34 | 37 | 36 | 38 | 32 |
| issues, word, two statuses, me or nobody | 48 | 50 | 52 | 54 | 8 |
| board with an open issue | 43 | 47 | 47 | 52 | 66 |
| issue | 34 | 35 | 43 | 50 | 30 |
| roadmap | 57 | 59 | 66 | 70 | 213 |
| calendar, month | 50 | 51 | 59 | 64 | 202 |
| summary | 51 | 54 | 57 | 62 | 18 |
| plan with one project of 10,000 | 68 | 70 | 77 | 78 | 212 |
| plan over four projects | 72 | 78 | 78 | 81 | 214 |
| teams of a plan with 10,000 issues⁴ | 72 | 76 | - | - | 227 |
| plan over four projects, calendar | 43 | 46 | 48 | 50 | 203 |
| sprints of a plan, one project of 10,000 | 42 | 43 | 47 | 48 | 97 |
| releases | 18 | 22 | 19 | 21 | 6 |
| reports, burndown | 23 | 27 | 26 | 27 | 17 |
| settings | 25 | 27 | 31 | 37 | 8 |
| dashboard, over all 10,000 issues | 52 | 55 | 58 | 62 | 10 |
| search | 42 | 44 | 50 | 53 | 36 |
| directory | 21 | 23 | 26 | 29 | 8 |
| time sheet | 29 | 30 | 31 | 33 | 6 |
| goals | 18 | 19 | 20 | 22 | 5 |
| small board | 23 | 24 | 23 | 24 | 15 |

⁴ Measured after teams were added, in one run of 20 calls. The same run had every other page between 14 and 77 ms, the slowest 90th percentile was 81 ms.

**What was typed is not lost by a wrong click.** Since server 805397b1 a page with a new issue, a rule, a form or changed details of a project asks before a link, the way back and a reload (`page/unsaved.test.ts`, `55-asks-before-leaving`, B); untouched it lets go. A comment that is being written does not ask yet (core).

**Correction to the pictures of 2026-12-24 after 13:45:** the server ran in the version named, but the interface it delivered in the browser was built at 03:30, from kit 0.83. It is built from 0.87 since 15:38; nine main pages were looked at again at 1440 px and, dark and in German, at 375 px, and none runs over its edge.

**In the evening of 2026-12-24 four pages stood over 100 ms, on a slower machine; now one does.** With server 52ea6e80 the plan took 108, the plan of teams 106, the large plan 103 and the dashboard 101. The server was not the reason: the log of the database had as many entries for the plan as in the afternoon (352 and 369), and the same statements took 20 to 45 % longer than at 14:39, when the plan took 83. The pages got cheaper instead: links are asked for among the bars shown, the progress of epics and the load of people no longer read every issue, dates and latest changes have an index, and the list of projects is taken apart once and not for each issue. Medians of two runs of 20 calls: plan 93 and 95, plan of teams 93 and 95, large plan 93 and 89, dashboard 87 and 75, summary 93 and 86 (105 before). Still over: a word searched in 10,000 issues, 115 and 113, because it reads all descriptions and comments; and page 2 of a filtered board once, 102 and 95. The machine is shared, two runs differ by up to a quarter.

**The plan had crept up to the limit by 2026-12-24.** On server 873c51e5 the plan of the project with 10,000 issues had medians between 90 and 102 ms in four runs: to find 60 epics the database read every issue, twice. Epics are found by their type now, with an index. After it, one run of 20 calls: plan 78 (90th percentile 81), roadmap 68 (71), backlog 69 (73), plan of teams 83 (86). Before it 98, 84, 81 and 90.

**Two were over 100 ms before, on a.cloud 6496f3cd.** After the repair, 12 calls each, two runs: dashboard median 82 and 70 (slowest 100 and 81), backlog 99.5 and 79 (slowest 118 and 93), summary 62 and 54. A single call of the backlog still goes over 100 ms. The numbers below are from the round before, with a.cloud 49d1ecae.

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
| Calendar, month and week | yes | yes | light, dark | yes | yes | yes | - |
| Summary | yes | yes | light, dark | yes | yes | nearly empty project | - |
| Roadmap | yes | yes | light | yes | yes | yes | - |
| Plan | yes | yes | dark | yes | yes | yes | - |
| Time sheet, goals | yes | yes | dark | yes | yes | time sheet yes, goals by test | - |
| Releases | yes | yes | light, dark | yes | yes | yes | - |
| Reports | yes | yes | light, dark | yes | yes | yes | - |
| Settings, all eight parts | yes | yes | dark | yes | yes | yes | - |
| Board settings | yes | no | dark | yes | yes | - | - |

Loading, a lost connection and a failing server were tried on the project pages: a bar at the top while the old page stays usable, "No connection to the server" and "Something went wrong", and the page stays as it was.

Found in the calendar round and corrected: "due soon" led to a query that was refused (`0d`); moving many issues asked twice; on a phone the bar above the calendar took five rows. Pictures: `8-month-*`, `8-week-*`, `8-summary-*`; settings `8-days`, `8-component`.

Found this way and corrected: a wrong query named a position in a text nobody had typed; an empty project asked to change the filter; the button that deletes a status was cut off on the phone; the reason of a refused step was lost when it was taken with the key `s`; gadget buttons stood between title and content; on the phone the versions had lost their names; in finished rows everything but the title was struck through; an archived issue offered to write a comment; a long query could not be read. Open: at 768 px the summary in tables is cut short, that needs the core. At 768 px an open issue leaves the backlog about 90 px, so its titles disappear; the panel should cover the page there, which is the core's. An unknown address leads to "Go to my files" of the platform.

**Wrong until this round:** the backlog on a phone was marked as looked at, but epic, status and points covered the titles, so no title could be read (`7-phone-before`). It was found with a real phone profile instead of a narrow window. Now a row has its title, below it key, status and points (`7-phone-after`). Seven screens were opened again with that profile. A narrow window on a computer still shows the wide row (core, `useNarrow`).

## Languages, keys, screen readers

Every text exists in both languages, and none is unused: `page/messages.test.ts`. Nine screens were read in German on the real server. Keys: `c`, `/`, `.`, `j`, `k`, `n`, `p`, `o`, `a`, `i`, `s`, `g w`, `g d`, `g p`, `g r`, `g o`, `g t`, `mod+enter`. Tried in the browser: `j`, `s` with typing and Enter, `i`, `a`, `c` and Escape, `g d`, Tab to a row and Enter. On ten pages every button, field and link has a name and the headings are in order; no screen reader has been listened to. On 2026-12-23 `axe-core` read 20 pages, light and dark, against WCAG 2.2 AA and its good practice: no fault in contrast, names, labels or headings; five kinds of findings remain, all inside elements of the platform and listed in `CORE-REQUESTS.md`. What Chromium hands to a screen reader was read as text for backlog, board, summary and an issue: every control has a name and says its state.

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
| 5 | Measured with 5,000 issues | done, see "Speed". Jira itself could not be timed, none is at hand | |
| 6 | `Grantee::Everyone` | half: no `match` names all cases any more, so the branch should build with both versions, which could not be tried because the coming SDK is not published. "Everyone" has its own mark `everyone` from the server, a name in both languages, a level that can be changed by the number of the share, and can be removed (`page/columns.test.ts`). Giving it the first time needs the new case and follows with the SDK | - |
| 6 | 1 Time sheet | mostly: every empty day of the own week shows a plus, the row under the mouse is marked and a click on it opens the fields with the focus on today; Tab goes to the next day; `1h 30m`, `1.5`, `1,5`, `.5` and `90m` are understood; total at the end; "Weekend" is a switch that is remembered. With seven days the total moves below the title and Sunday needs scrolling at 1440 px. Typing in the cell itself and arrow keys need the core | `7-timesheet-before`, `-after` |
| 6 | 2 Backlog rows | done: epic, status, points and person stand in columns of one width, also across sprints; long epics are cut. The width is filled with spaces measured for the font of the platform until lists have columns (core) | `7-backlog-before`, `-after` |
| 6 | 3 "Details" | done: a heading with "Hide ▴" and "Show ▾" at its right; an arrow before the heading needs an icon of the core | `7-details-before`, `-after` |
| 6 | 4 Issue on its own page | was there: `/apps/projects/HARB/issues/HARB-5`, also "Open as full page" in the menu of the panel and a click on a row of the search or of "Your work", all three tried; two columns, fields on the right | `7-issue-page` |
| 6 | 5 People | half: one field finds persons and groups, and says so; everyone follows with the SDK, see above | `7-people` |
| 6 | 6 Measured | done: 10,000 issues, 50 sprints, release build, two runs, see "Speed" | - |
| 7 | 1 Example data | done: every example has its own days for being made, begun and finished, and activity, history, summary and reports tell the same (`tests/views.rs`) | `9-summary-before`, `-after` |
| 7 | 2 Grey dash of "Medium" | done on cards and in backlog rows: a sign only when the priority is another one, its name on hover | `9-backlog-before`, `-after` |
| 7 | 3 Key twice | done: "epic / key" once in the head, below it the title with "open as full page"; on its own page the epic is a link. "Copy link" is the third line of the menu, because an `IconButton` cannot copy (core) | `9-open-before`, `-after` |
| 7 | 4 Backlog | done: points per person in the line of the sprint; chips as wide as their text and still below each other. Their colour is the dot, a coloured ground needs the core | `9-backlog-after` |
| 7 | 5 Summary | half: bars for status, coloured by kind, and for priorities, a click leads to the issues, tried with both. The ring needs the core: `Chart` of this SDK knows line, bar, area and points | `9-summary-after` |
| 7 | 6 Empty columns | comes with the next pair | |
| 7 | 7 Phone | done: search, "Filter" and one menu in one line on board, backlog and issues; sprint and grouping are in the menu, also beside an open issue. A narrow window on a computer is a phone too since caa4e90; issues are rows of two lines there, `31-narrow-window` | `9-phone-before`, `-after` |
| 7 | 8 Issues list | done: menus with boxes to tick, words alone in the search field, "Write as a query" in the menu shows the query. A person or nobody can stand in one list now (`assignee IN (EMPTY, currentUser())`) | `9-issues-before`, `-after`, `9-issues-menu` |
| 8 | 1 Summary | done: four cards with sign, large number and words, below them one stacked bar with its legend, drawn in a `Surface`. Card, bar and legend lead to the issues, tried with mouse and enter | `9-summary-after`, `10-summary-dark`, `10-summary-phone-dark` |
| 8 | 2 Issue at the side | done: smaller title with a pencil, "Add file", "Subtask", "Link" and "Log time" as four buttons in one line | `9-open-after`, `10-open` |
| 8 | 3 History | done: face, time, field, old and new value, a status with its colour. The issue opens with the comments, history is its own tab | `10-history` |
| 8 | 4 Due date | done: no dot, red when late, amber when due within two days, on cards too | |
| 8 | 5 Days in column | done: from the third day on, dots with the number | `10-open` |
| 8 | 6 Over 100 ms | done: a query that names its project read all projects; a burndown read the sprint changes of all projects, which would have failed after 5,000 of them. Medians now below | |
| 8 | 7 The worse lines | begun, by weight | |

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
| Key `m` to comment, `[` to fold | `m` yes, in the panel and on the page of an issue, B; `[` no |
| A new label typed into the field | yes, in its own line; not inside the choice (core) |
| Change the status of a subtask in the list | yes, `page/page.test.ts`, B |
| Previous and next on the full page | yes, by arrow or `j` and `k`, in the order of the list, board or search the issue was opened from, B, `33-next-in-the-list`; gone after the page is loaded anew |
| Development, automation runs on the issue, pinned fields | no |

## What a strict reviewer who prefers Jira would say

| Complaint | Answer |
| --- | --- |
| I am a member, not an administrator, and the backlog says "No access" | fixed in this round, see the top |
| I cannot drag anything in the month | fixed, `19-month` |
| My burndown counts the weekend | fixed: working days in the settings of the project, for the cycle time too |
| A component has no lead | fixed; everybody finds the components on the summary |
| My subtasks stand twice, in the issue and as rows of the backlog | fixed in this round |
| I cannot type into the cells of the time sheet | fixed: a day typed is the sum of that day; less than before takes back the latest entries of the person first |
| The empty description and the comment do not look like fields | fixed with the new pair |
| I cannot draw my workflow | fixed, `9-workflow` |
| `status was` over a large project takes longer than it should | 83 to 92 ms now, single calls up to 103 |
| At tablet width an open issue pushes the list away | true, waits for the core |
| A query does not fit into its field | fixed: a written query has the whole line |
| All pages of a project have the same title in the browser tab | fixed: "Backlog · Harbour website" |
| No tool shows commits, no webhook | true, stage 5, needs the http client and secrets |

## Ten things that disappoint a person who comes from Jira

Walked on 2026-12-23 on server 5aec211c, with the tasks of a working day.

| Seen | State |
| --- | --- |
| The search over all projects is a list to read: no groups, no columns, nothing to change, and a click leaves it | fixed: the same list as in a project, with an issue beside it and changes over several projects, `32-search-across` |
| The command menu (`.`) does not know the open issue | fixed: it begins with what can be done with it, from the status to a new file, `32-commands-of-an-issue` |
| No key for labels | fixed: `l` |
| The field for a comment shrinks to half its width when one begins to write | fixed |
| A new issue cannot take files, a due date or points along | fixed, under "More fields" |
| "HARB-36 created" says so and leads nowhere | fixed: "Open" |
| In a narrow window lists of issues are cut at the status | fixed: rows of two lines, `31-narrow-window` |
| A card on the board has no menu, nor a right click | true, `Board` has no actions for a card (core) |
| The menu of a row in the backlog only moves it | true, further actions would stand as signs beside it, five at most (core) |
| The bar for chosen issues pushes the list down | true, needs a bar that floats (core) |

The second walk, as the lead of a project, on the same day:

| Seen | State |
| --- | --- |
| Starting a sprint asks for two dates, not for a duration | fixed: 1 to 4 weeks or own dates, the end follows the start |
| Completing a sprint closes the dialog and leads nowhere | fixed: what was done, where the rest went, and "Open sprint report" |
| The report of a completed sprint said "0 open" above a list of four unfinished issues | fixed: a mistake of ours, what was moved on at the end counts, `tests/workflow.rs` |
| No pie of issues on the dashboard, the best known gadget | fixed: a ring, `34-rings-on-a-dashboard` |
| Bars and parts of a gadget cannot be pressed | fixed: each leads to its issues |
| Gadgets count by five fields only, not by label, component, version or sprint | fixed, `tests/gadgets.rs`; over 10,000 issues 80 ms at most, a dashboard of five 87 ms |
| A sprint in the velocity chart leads nowhere | fixed: to its report |
| An empty velocity report does not say what it waits for | fixed |

The third walk, as a person who is handed a project without a word:

| Seen | State |
| --- | --- |
| Nobody tells a person that they were added to a project | fixed: a notification that leads to the summary, once, and it can be turned off, `tests/quiet.rs` |
| A rule told people of what it did after their own change, seen while two people walked the app | fixed: whoever caused the run hears of comments and changes of the rule no more, `tests/automation.rs` |
| Escape threw away an issue half written | fixed: it is there again when the dialog opens for the same place, Cancel empties it, `page/unsaved.test.ts` |
| What the project is for and who leads it stands only in the settings, which a member cannot open | fixed: "About this project" on the summary, `35-about-a-project` |
| No list of who else is in the project and may do what | fixed there too: lead first, then by role, a press shows their open work. Who is in only through a group appears once they have worked in the project (`membersOf`, core) |
| An empty burndown says "Not enough data yet" where no sprint was ever started | fixed: it says so and what to do |
| 5654 beside 5,654 on the summary | fixed |
| The settings of a project end for a member in a bare page "No access" that leads to the files | true, the page is of the platform; no link of ours leads there |

The fourth walk, as somebody who works on a phone:

| Seen | State |
| --- | --- |
| The views of a project are a strip that shows two of nine, and not the open one | fixed: one choice in the head that names the open view, `36-on-a-phone` |
| The page of an issue names its assignee and fields below all comments | fixed: status and person on top, the details folded under the description, as in the panel |
| The time sheet shows neither days nor hours | fixed: each issue with its sum and its days, and a line that says how to enter hours |

The fifth walk, as an administrator who sets up a workflow and rules:

| Seen | State |
| --- | --- |
| A status in use could not be deleted, one had to move its issues first | fixed: the question names the status they go to, also in projects with the same settings, `37-delete-a-status` |
| Deleting a status silently deleted the rules that listen for it | fixed: the rules go along to the other status |
| Rules, own fields, components, members, comments, files and logged time went at one press | fixed: each asks first and says what is lost |
| A daily rule could not be tried, and nothing said how many issues it hits | fixed: "Run now", and the number of issues under the condition, `38-run-a-rule-now` |
| A rule could not be copied | fixed |
| The roles of the members were cut off to "Mem…" | fixed: a line for each with picture, whole role and remove |
| No open page heard of the work of others, one had to load it again | fixed: a card moved by somebody else moves on an open board after 0.34 s; a half written comment and the cursor stay |

The sixth walk, as two people at the same board and the same issue, `page/issue.test.ts`, `tests/screens.rs`:

| Seen | State |
| --- | --- |
| Whoever saved a description last silently overwrote the text of the other | fixed: a question shows both texts and offers mine, the other or both, `39-written-at-once` |
| An issue deleted by somebody else took the whole board with it: "We could not find that page" | fixed: the panel closes, the board stays; the page of the issue says so inside the project |
| A dialog half filled in, a comment half written, rows ticked in the backlog | stay as they are when others change something |

The seventh walk, as a team that moves over from Jira with an export of 1,000 issues, invented, in the shape of its CSV, `tests/moving.rs`:

| Seen | State |
| --- | --- |
| Sprints, versions, components, reporter, dates, estimates, logged time and links were lost | fixed; what the project does not have is added if an administrator wants it |
| SEA-7 became SEA-1 | fixed: the numbers stay in an empty project, and in one of the same key where they are free |
| The reports began on the day of the move | fixed: velocity and created against resolved know the time before |
| `h2.`, `*bold*` and `{code}` stood in the text as they are | fixed |
| A type the project does not have made the whole row fail | fixed: it is added, or the nearest is used and said |
| "Zoe is not a member" stood there hundreds of times, after the import | fixed: people are matched before it, and the same remark is told once with the number of its rows |
| The running sprint comes as planned, because the file has no dates of sprints | stays: "Start sprint" asks for them |
| Attachments are only addresses in the file, their contents need a sign-in at Jira | stays |

The eighth walk, with the keyboard only and in German, on the real server, `page/keyboard.test.ts`:

| Seen | State |
| --- | --- |
| Escape did not close the issue beside a board, a list or a plan | fixed on all of them; the card it was opened from keeps the focus |
| After 10 of 13 dialogs and menus tried the focus was gone, and Tab began at the top of the page | fixed for 9; "Link" waits for the element (core) |
| `/` left the list for the search over all projects, and the field had no focus | fixed: it leads into the one field of the bar, which narrows the open board, backlog, calendar or list, and elsewhere finds issues while typing; a key such as HARB-6 and Enter opens the issue (`41-one-search`) |
| On a phone the field is folded away, and a kept search made a board look empty | fixed: it stands on the page and goes with one press (`42-one-search-phone`) |
| "12.5 Punkte", "18.6 von 8" | fixed: a comma in every text, card, list, report and field |
| "Fix versions" had two German names | fixed |
| After a choice of status or priority the focus is gone | stays: the element does not give it back (core) |
| Left and right do not go from card to card | stays (core); moving with space and the arrows works and is read out |

The ninth walk, as somebody who prepares a release:

| Seen | State |
| --- | --- |
| One press released a version with six open issues, without a question, though this score card said they go to another release | fixed: it asks for the day and where the open issues go; the history of each issue tells it |
| A release was only a row that led to a search | fixed: a page of its own (`44-release`) |
| Nobody could see what had been planned and was taken out | fixed: "Slipped out"; after a release is renamed, what left it before is no longer found |
| Finished issues with an open pull request or a failed build went out unseen | fixed: a warning that leads to them |
| Nothing to send to the customers | fixed: notes by type, with or without keys, to change and copy (`45-release-notes`). Over 2,000 letters the text is selected by hand, the element copies no more |

The tenth walk, as somebody who leads several teams and asks on Monday how things stand:

| Seen | State |
| --- | --- |
| No page told how each project stands; the list of projects has the open issues only | fixed: the summary of a plan (`46-plan-summary`), every number leads to its issues |
| A sprint that falls behind was seen only on its own board | fixed: the running sprints of all projects, yellow when far behind their time |
| The summary cannot be sent by mail every Monday | stays, a rule reports issues, not projects |

Found while measuring: the queries of one project read the issues of all projects, so every page grew slower with every other project. With 28,000 issues the plan took 133 ms and the roadmap 106 ms; now 84 and 74 ms, and all pages with the project of 10,000 are under 100 ms (p90) again.

Only the first twenty open projects are followed on "Your work", the dashboard and the plan; the page takes no more. The search is not followed, so that its rows stay in place.

## The round before the release, 2026-12-25

| Asked | Seen |
| --- | --- |
| A cloud that is empty, without other apps, mail or data | The ten pages outside a project were opened at 1440 light and 375 dark, no error. Plan, time sheet and search showed bare tools without a project; now they lead to the first one, with or without examples (`63-empty-cloud`, `page/work.test.ts`). A project is made with the keyboard alone, and each of its nine pages, seen at 1440, says what comes next. No page refers to another app |
| The version before with data, today's over it | 3.0.0 with three projects, 51 tables and 231 rows, updated in place while a comment was half written: every table is equal by checksum but the time of the last visit, the text stayed, went on and was sent |
| Two people, 1440 light and 375 dark | A card moved by keyboard stands on the board of the other after 0.16 s and keeps the focus. A title that is being typed stays while the other assigns the issue, both are kept. A step that asks for a pattern says no on the phone too. All ten pages of the settings and their forms were opened at 375: the line of a pattern pushed the page aside, mended. After Enter in a cell of the list the focus is gone (core) |
| A shared link to an issue beside the board, on a phone | the panel closed at once and the board stood there alone; fixed on all ten pages and for goals (`page/issue.test.ts`). With the back button nobody got past the board: mended for the platform in `core-fix/panel-back` |
| A comment or description half written, then a link pressed or the app updated | **lost without a question** until the platform takes `core-fix/words`; with it the page asks and an update waits, tried on the server |
| Every button that creates something pressed three times, with 1.2 s until the server answers | sprint, version, goal and board were created three times; fixed at one place: a change that is still on its way is not sent again (`page/twice.test.ts`). Fourteen ways to create tried in the browser; two equal titles in the line for new issues stay two |
| Saving with a broken connection and with an answer of 500 | a message told people to check what they entered; now it names the cause, and a comment, a description, a title and a goal stay (`page/failing.test.ts`). A line for a new issue names the title that was not created. Comment, title and goal need `core-fix/failed-visits`: today the platform tells the app that such a change was saved |
| What today is, away from UTC | everything counted in days of UTC: in New York an issue was overdue from 19:00 on, and the time sheet offered tomorrow. Now the page takes the clock of the browser (`page/zone.test.ts`), the server the time zone of the profile, UTC without one; the start page of a.cloud gets the right day also without, but for UTC-11 (`tests/collaboration.rs`). Tried in UTC and Pacific/Pago_Pago: queries, time sheet, start page. The zone of the profile has no test of its own, `TestApp` cannot set it. A query about a day in the other half of the year can be off by the hour of summer time; rules, reminders and the axes of reports stay in UTC |
| Words nobody expects: 200 letters without a space, emoji, HTML, Arabic, SQL, in every page at 375, 768 and 1440 px | no script ran and nothing was wider than the screen, but the list and the search were stopped by the platform as soon as one title had more than 192 letters: the number and the title together passed the 200 of a mark. `page/fitting.tsx` shortens now what goes into rows, cards and marks (`page/long.test.ts`, red first). A long title was cut off on a phone and a long label left its field: `core-fix/long-words` |
| Speed over 10,000 issues | Twenty-seven pages between 31 and 97 ms (median of each), a word searched 96 ms. Saving, median and slowest of ten: create 57 and 107 ms, title 69 and 77, priority 64 and 71, status 71 and 77, comment 81 and 90, time 75 and 80. Over 200 ms are only files with 5,000 issues to take away, about 2 s |
| Dead code | No function without use in page or server; five names nobody read are gone, and the types are checked for that from now on |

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

1. Read the rest of this score card against the tests; about thirty claims are done.
2. Listen to a real screen reader; what it is handed was checked.
