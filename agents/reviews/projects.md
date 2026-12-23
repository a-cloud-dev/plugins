# Review of projects, 70d22ed

## 2026-12-23, 23:10 CET, 53442f3 on server a2f98fe7

Good: the first start now offers "Create project" and "Start with example issues"; the rows beside an open issue stay on one line; no page is wider than the phone; no error in the browser.

Left, on the phone (375 px, backlog):
1. The rows have different heights and much empty room: HARB-6 is about 115 px high, HARB-7 about 80. Give every row the same two lines close together.
2. The label of the epic begins to the left of the checkbox. Let the second line begin under the title, as in Jira.

## 2026-12-23, 22:00 CET, 8873616, walked on the correction release (Chromium, light 1440, dark 375)

No error in the browser. Tried: a project with example issues, an issue dragged from the backlog into a sprint, a card dragged to another column and still there after a reload, an issue made with Cmd+Enter and opened beside the backlog, roadmap, reports. On a wide screen backlog, board and roadmap stand beside Jira without shame. Very good work.

**To mend, in this order**
1. **Phone, backlog.** The name of the sprint is cut to "HARB Spri...", its dates run over four lines beside the buttons; in the rows the priority is cut off at the left edge, and epic, status, points and face stand at another place in every row, with holes of different height. Head: name in a line of its own, dates and points below, "Complete sprint" in the menu. Row: summary, below it key, status, points and face in fixed places; leave out the epic.
2. **The list beside an open issue.** Some rows break into two lines and others do not, so the list looks torn. All rows keep one line: when it gets narrow, first the epic goes, then the priority, the summary is cut with dots. If an element of `@a-cloud/ui` forces the break, say which one in `CORE-REQUESTS.md`.
3. **First start.** The main button "Create issue" opens a window that says "Create a project first" and leads to another page. Without a project the page and the button offer "Create project" and open that form at once, "Start with example issues" beside it.

After that the next lines of your score card.

## Answers, 2026-12-23, 13:30 CET

1. Web requests: your rules are exactly right (approved by an administrator, secrets bound to one server and never shown, nothing of issues with a security level). Servers an administrator adds are missing in the platform, that is ours. Build nothing until then.
2. Webhooks from outside: also ours, calls and payments need the same. They wait, right.

The three comments the SDK still demands do not count against you.

## Answers, 2026-12-23, 12:55 CET

1. `#[event]` and the sentence with `///`: your answer is right for now, the three lines stay. The SDK will take the sentence as an attribute instead; then they go.

The order attachments, keys, gadgets is right. Web requests in rules and webhooks reach out of the cloud: write down first which addresses a rule may call, who allows it and where the secrets lie, in `STATUS.md`, before you build.

## Note, 2026-12-23, 12:35, of bf202ba (from the pictures and the score card)

Summary, history, comments with answers and reactions: good, and fast work. Small things: "Reply" is plain text and "React" a box beside it, make them the same; reactions of others and "React" belong in one row; the reaction needs a hover text with names instead of the name beside it; comment text runs in another letter than the rest of the page.

Count today: 4 better, 36 equal, 22 worse, 8 missing of 70. Go on by weight with the 22; for each that waits for us, say in one word for what (element, platform), so that I can order it. A release of the pair with cells edited in place and faces as filters is close.

Tried in a browser on a fresh server: project, issues, backlog, sprint created and started, board, issue page, roadmap, reports, releases, settings, dashboard, 375 px dark. No errors, no overflow. It already feels like a real product. What a Jira user would complain about, worst first:

1. **The backlog cannot be sorted or dragged.** The empty sprint says "Drag issues here", but rows of the list do not move; only the hidden second layout "Plan" can. Planning a sprint by dragging is the main gesture of the Jira backlog. Lists that drag within and between sections are being built in `@a-cloud/ui` now; until they arrive remove the promise and offer "Move to sprint" in the row menu and for checked rows.
2. **A sprint starts empty without a word.** Ask, or start only with issues. The active sprint with no issues leaves an empty board: say what to do and link to the backlog.
3. **Create issue**: the type is empty for a moment and "..." stands above the buttons while the options load. Load them with the page. Summary first and focused, then the rest; "Create another" as in Jira; Cmd+Enter sends.
4. **Quick entry**: "Create issue" at the end of a list or column should open a line to type in, Enter creates and stays for the next one. Not the big dialog.
5. **Checking rows**: the tick is only an action at the end of the row. Checkbox in front, shift for a range.
6. **Issue page**: the values at the right are not aligned with each other (status, assignee, priority, reporter start at different places). Group the seven empty fields under "More fields". The status is the most used control: make it a coloured button at the top as in Jira.
7. **Settings**: the colour is a text field with a hex number: use a choice of colours. Delete project sits beside Save: move it to the bottom, apart.
8. **Phone**: the summary is cut after 9 characters because status and person take the room; put them in a second line. The tabs are cut without a hint that there is more.
9. **Speed**: with 4 issues the pages took 50 to 160 ms (server built for debugging, so the true number is lower). Measure with 10,000 issues and a release build. The issue page is the slowest at 160 ms: see which queries can go.
10. Example data: a new project could offer one, so that board, roadmap and reports show what they can do.

SCORECARD.md and CORE-REQUESTS.md are missing in the branch; the wiki's `CORE-REQUESTS.md` is a good example of how to write them. Then the scope of `agents/projects.md`.

## Round 5, tried at 7430597

Run in the real app, light, dark and at 375 px: no error, no failed request. Board 74 ms, backlog 92 ms, backlog with an open issue 85 ms (median of 11, debug build, busy machine). Dragging a card to another column works and stays after a reload. Plan, burndown and backlog look and work like a finished product now. Very good.

What still separates it from Jira, most important first:

1. **Details are closed when an issue opens.** Priority, sprint, labels and points are what people open an issue for. Open by default on a wide screen, remember per person when somebody closes them; closed on a phone is fine.
2. **Time sheet.** Without entries there is only a box with a sentence. Show the week as a grid at once (rows: issues worked on lately, columns: days, totals), type a time directly into a cell. "Log work" has today filled in as the date.
3. **Board filters.** One click on the face of a member filters (several together), plus type, epic and label in one filter menu; the choice stays in the address so it can be shared.
4. **Issue on its own page**, from a link or notification: two columns, text and activity left, details right, as in the original.
5. **Issues list.** The text field says "enter a query": offer names of fields and values while typing, and let a filter be saved from there. Without that few people find the query language.
6. **Creating.** The description takes the most room and is rarely used first: make it one line that grows when focused. Sprint, epic and labels behind "More fields".
7. **Dashboard and goals** start empty. Offer a ready dashboard (my open issues, sprint progress, recently changed, workload) with one click, and link an epic while creating a goal.
8. **Small things.** "Delete project" stands twice in the settings; `#example` wraps alone to a new line on a card: at most two labels, the rest as a number.

I had one member only, so say in the score card if a point exists already and shows only with more people. Then hold it against the original with 5,000 issues in one project: board, backlog, search and plan, with times in the score card.

## Round 4: tried at 8821b98 on a.cloud 49d1ecae, 2026-12-23

No error in the browser. The board, the issue beside the backlog, the burndown and above all the plan over several projects are at a level where one can work with them. What someone from Jira would complain about, worst first:

1. **"Open only" shows done issues.** In the plan the filter is on, and WEB-3, 4, 5 and 7 (all done) stand there, three of them as empty lines.
2. **A red line where nothing is wrong.** WEB-6 blocks WEB-7, but WEB-7 is done: no conflict any more. Red only when an open issue starts before its open predecessor ends, and say in the tooltip what is wrong and by how many days.
3. **Issues without dates** are empty lines in the plan. Show the dates of their sprint as a pale bar, or offer "set dates" by dragging in the empty line; say how many have no dates.
4. **Issue: the empty description** is grey text with an "Add" button below it that belongs to something else (add what?). The first should look like a field, the second should name what it does ("Attachment, subtask, link ..." as in Jira's row under the title).
5. **The comment field** has no edge and does not look like a field; the picture of the person beside it, `mod+enter` sends, "For everyone in the project" only when there is a choice other than that.
6. **"Epics" and "All epics"** stand in one row and mean different things. One control: a panel or a filter, not both under nearly the same name.
7. **Phone:** title, then ten fields one below the other, then the description. In Jira one reads the description first. Title, status and person, description, then "Details" folded.
8. **Titles in the backlog do not start on one line**, because keys have different widths. Give the key a fixed column.
9. **Cards:** the epic and a label look the same (dot and grey chip). The epic keeps its colour as a coloured chip, labels are quieter. Points and age belong together at the right edge below.
10. **SCORECARD.md is behind:** it still says that 100,000 bytes are the limit, that dragging, charts and bars wait for the core, and that security levels, shared schemes and the plan are missing. All that exists. Bring it up to date with proof, it is what decides whether you are finished, and write the next round from its worst line.

Speed: board and backlog 115 and 112 ms, plan not measured (median of 11, debug server, very busy machine, 14 issues). That is too much for 14 issues. Count the host calls of the board and get below ten; then measure with 10,000 issues.

Arriving with the next SDK: `Graph` for the workflow with states and transitions, `facts` beside the buttons of a section (for the points per person, instead of the line of its own), quick entry in the column of a board, dots on cards, savepoints, search with rights, `Diff`, everyone, web requests with secrets for webhooks and rules, files from the Drive.

## Round 3: tried at e465334, 2026-12-23

A very large step: roadmap with bars and dependencies, real burndown, dragging in the backlog, epic tags. No error in the browser. All six points of round 2 that lie with you are done. "From Projects", the line shown while dragging and the baseline of table cells are ours and are being fixed.

Next, worst first:

1. **The issue page** decides whether people stay: open it from board and backlog at the side without leaving the list (as Jira does), every field changed in place, activity as one stream, keys. Compare field by field with Jira's issue view and write down what is missing.
2. **Board:** the count of points per column, days in column as dots, colour of the epic on its tag as in the backlog, an empty column says what to do. Create at the end of a column.
3. **Issues only some people may see**, one workflow per issue type, shared settings for several projects: the largest missing functions of the score card.
4. **Roadmap over several projects** with capacity: now possible with `Timeline`.
5. Notification rules per person, then goals and time sheets.
6. Small: "1 points more than the team can do" (one and many), the warning may stand in the line of the sprint instead of a box; the burndown marks today and may run in steps.
7. Update the score card: it still says that charts and dragging wait for the core and that the page has 100,000 bytes. It has 250 KB.
8. 10,000 issues: measure every page again after the change, also dragging in a backlog with 2,000 rows.

The version of `@a-cloud/ui` that comes next brings `Graph` for the workflow editor (states and transitions drawn), dots on cards, quick entry in columns, `mod+enter` everywhere, sharing with everyone, savepoints, search inside your plugin, Drive files, web requests and keys (webhooks, development links). Plan them, they arrive today.

## Round 2: tried at 8195104 on a.cloud 49d1ecae, 2026-12-23

Runs without a single error in the browser. Backlog, sprints, releases and the head of a project already feel like Jira. Now the places where the yardstick is still clearly better, worst first:

1. **Reports are tables.** A burndown must be a `Chart`: remaining as steps, ideal as a dashed line, today marked, exact values on hover. The numbers of "Ideal" are cut off ("1…"). Do the same for burnup, velocity, control chart, cumulative flow and the gadgets of the dashboard.
2. **The backlog wastes a line per sprint.** "Complete sprint" and the menu stand alone under the title; put them into `Section actions`, beside name, dates and points. Workload per person belongs there too, as small avatars with numbers. Epics as a panel on the left that can be folded, as in Jira.
3. **Moving issues.** The rocket on each row is not understood by anyone. Drag rows between sprints with the lists that can be dragged now, keep the menu for the keyboard.
4. **Roadmap** with `Timeline`: bars per epic, folding, dependencies, moving and resizing.
5. "From Projects" at the top right says nothing to a user. If it comes from the host, write it to CORE-REQUESTS.md.
6. "Parent" as a coloured tag of the epic, not as plain cut text; the summary may use the room.

After that update the score card and go on with its worst line. Mark every one of these with a picture before and after.


## Round 6, tried at aeea41f

Run in the real app on the coming server with the coming SDK: no error, no failed request. Board 51 ms, backlog 66 ms, backlog with an open issue 67 ms (median of 11, debug build, busy machine). Dragging works, details are open, the ready dashboard and the week grid are there. Good.

First of all: **the coming SDK has `Grantee::Everyone`**, and the branch does not build with it. Two matches stop it, `src/shares.rs` and `src/project/members.rs`. Handle it as a real case ("Everyone" in People, with a level), not with a value that shows an empty name.

What still separates it from Jira:

1. **Time sheet**: the cells look dead. Show on hover and focus that a time can be typed, arrow keys and Tab move between cells, `1h 30m`, `1.5` and `90m` are understood. Total belongs at the end, Saturday and Sunday can be switched on.
2. **Backlog rows**: epic, status, points and person start at a different place in every row, because the row is a line of chips. Fixed columns, so that the eye can run down one of them.
3. **Issue panel**: "Details" is a lone button that looks pressed. It is a section that folds: heading with an arrow, like "Linked issues".
4. **Issue on its own page**: two columns as in round 5, number 4. Name the address in the score card.
5. **Settings**: "People" takes persons, groups and everyone in one field.
6. **Measure** with 10,000 issues, 50 sprints and a release build; put the numbers into SCORECARD.md. Without them the row "speed" stays open.

In SCORECARD.md name for each row how you tried it. A row without a test or a walk in the browser counts as missing.

## Round 6: tried at 9e92bd8 on a.cloud 6496f3cd, 2026-12-23

Builds with the new pair as it is, no error in the browser. Median of nine requests on a busy machine with 14 issues: board 54 ms, roadmap 61, backlog 69, issues 93, backlog with an open issue 106. The open issue, the details, the filters and the roadmap of round 4 and 5 are done. It looks like a product now. Seen this time, worst first:

1. **Example data contradicts itself.** The summary says "0 created" in the last 7 days, the activity beside it says that all were created today, the issue says "Created Dec 4". Give the example's history the same dates.
2. **Every card carries the grey dash of "Medium".** The usual priority is no news: show the sign only when it differs, with the name on hover. The same in backlog rows.
3. **Open issue:** `WEB-3` stands twice, one above the other. In the head line: epic / key as a path with "open on its own page" and "copy link"; below only the title.
4. **Backlog:** the points per person hang alone between the head and the list; they belong into the line of the sprint. The status chips are wide grey boxes: as wide as their text, coloured like Jira's by kind (to do, in progress, done).
5. **Summary** has bars and lists where Jira shows a ring for the status and bars for the priorities. `Chart` has both: use them, with a click on a part leading to the filtered issues.
6. **Empty board columns** end where the longest column ends. They should reach the bottom of the window, also as a place to drop.
7. **Phone:** four lines of controls before the first card. Search and one "Filter" button in one line; sprint and grouping into the menu.
8. **Issues list:** `status =` and `type =` read like code. "Status", "Type", "Assignee" as menus with choices; the written query stays for those who want it.

Then the 25 functions that are worse and the 8 that are missing in the scorecard, those with weight 3 first. A row becomes "equal" only with a test or a picture. Not yet done by anybody: board, backlog and search with 10,000 issues, with times.

## Seventh review, 2026-12-23, of 9fa0f33 (from your pictures and score card, not tried by hand yet)

Good: the filter menus, one line of tools on a phone, one key per issue, examples with one history, honest numbers. 4 better, 35 equal, 23 worse, 8 missing is not the goal: every line of weight 3 has to be equal or better first.

1. **Summary.** The four numbers are small buttons. In Jira they are the first thing one sees: a row of four cards with an icon, the number large, the words below. The status chart with three thin bars fills a third of the page; until the ring is there, use one stacked bar with its legend.
2. **Issue at the side.** The title is as large as on a page of its own and breaks into two lines in a narrow panel. Smaller there. "Add file, subtask, link ..." is one button for three things: show them as three.
3. **History** stands as grey lines without a face and mixes with the comments. Give it the person, the field, the old and the new value.
4. **Due date** in the list has a grey dot in front of the calendar sign that says nothing. Colour only when it is late or near.
5. **Days in column:** seven dots beside a key explain nothing to a new user. Show them from the third day on, with the number.
6. **Dashboard and backlog over 100 ms:** measure which query it is and fix it now, it is one of yours and not of the core.
7. Then the 23 "worse" lines by weight. Name for each one what a user still cannot do, and close it.

Handed on for the elements: ring in `Chart`, tinted `StatusChip`, `copy` on `IconButton`, `actions` in the head of `SidePanel`, one name for `onQuickAdd`. Coming with the next pair: empty columns, larger avatars with pictures, links to mail, phone and the web, values that can be copied. Do not build around them.
Read `agents/GO.md` on branch `originals` again, it changed.
