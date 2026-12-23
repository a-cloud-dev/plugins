# Review of projects, 70d22ed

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

## Round 2: tried at 8195104 on a.cloud 49d1ecae, 2026-12-23

Runs without a single error in the browser. Backlog, sprints, releases and the head of a project already feel like Jira. Now the places where the yardstick is still clearly better, worst first:

1. **Reports are tables.** A burndown must be a `Chart`: remaining as steps, ideal as a dashed line, today marked, exact values on hover. The numbers of "Ideal" are cut off ("1…"). Do the same for burnup, velocity, control chart, cumulative flow and the gadgets of the dashboard.
2. **The backlog wastes a line per sprint.** "Complete sprint" and the menu stand alone under the title; put them into `Section actions`, beside name, dates and points. Workload per person belongs there too, as small avatars with numbers. Epics as a panel on the left that can be folded, as in Jira.
3. **Moving issues.** The rocket on each row is not understood by anyone. Drag rows between sprints with the lists that can be dragged now, keep the menu for the keyboard.
4. **Roadmap** with `Timeline`: bars per epic, folding, dependencies, moving and resizing.
5. "From Projects" at the top right says nothing to a user. If it comes from the host, write it to CORE-REQUESTS.md.
6. "Parent" as a coloured tag of the epic, not as plain cut text; the summary may use the room.

After that update the score card and go on with its worst line. Mark every one of these with a picture before and after.

