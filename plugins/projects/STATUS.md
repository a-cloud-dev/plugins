# Status of Projects, 2026-12-24

**Now:** on the pair 0.91.0, SDK 9e4384e and server 52ea6e80; all tests are green. `people()` is in: everybody who holds a right can be chosen at once, members of a group too, and our own list of people is gone (tried on the server). The plan, its teams and the dashboard are below 100 ms again over 10,000 issues, on a machine that is slower tonight; searching a word is not (113 ms). The numbers stand in `SCORECARD.md`.

**Done since the last review:** a rule listens to several events, and a step can run once for the whole run: every Monday one issue, one message for a release (`56-rule-that-runs-once`); a page with something unsaved asks before it is left (`55-asks-before-leaving`); rules delete issues, run at a chosen hour and are called by other services (`54-rule-at-an-hour`); own fields can be changed and have four more kinds (`53-edit-a-field`); steps of a workflow ask for a query, chosen people or a second pair of eyes (`52-step-conditions`). What was found on the way stands in `SCORECARD.md`.

**Next:** the rest of the score card against the documentation of Jira, then its worst lines (list cells, plan over several projects).

**Waits for** (since 2026-12-23, all in `CORE-REQUESTS.md`): members of a group for `membersOf`, promised for after 0.90.0; `#[event]` without a comment; pages without sign-in, for forms; choices in the cells of a `Table`; menus on cards and rows.

**Questions:** none.
