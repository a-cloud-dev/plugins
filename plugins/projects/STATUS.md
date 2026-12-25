# Status of Projects, 2026-12-25

**Now:** on the pair 0.92.0, SDK 711f257 and server 3889e446, version 3.1.0; all tests are green. `people()` is in: everybody who holds a right can be chosen at once, members of a group too, and our own list of people is gone (tried on the server). The plan, its teams and the dashboard are below 100 ms again over 10,000 issues, on a machine that is slower tonight; searching a word is not (88 to 121 ms, waits for a trigram index). The numbers stand in `SCORECARD.md`.

**Done since the last review:** a deployment reaches all issues since the one before; own fields and more on the cards of a board (`59-card-own-field`), as columns of the list, sorted and typed into the cell (`58-list-own-columns`), and choices that depend on each other (`57-dependent-choice`); a number has a unit (`60-number-with-unit`); several quick choices in one field no longer overwrite each other; a rule listens to several events, and a step can run once for the whole run: every Monday one issue, one message for a release (`56-rule-that-runs-once`); a page with something unsaved asks before it is left (`55-asks-before-leaving`); rules delete issues, run at a chosen hour and are called by other services (`54-rule-at-an-hour`); own fields can be changed and have four more kinds (`53-edit-a-field`); steps of a workflow ask for a query, chosen people or a second pair of eyes (`52-step-conditions`). What was found on the way stands in `SCORECARD.md`.

**Next:** the rest of the score card against the documentation of Jira, then its worst lines; next workflow steps with a pattern and own roles, points per person.

**Waits for** (since 2026-12-23, all in `CORE-REQUESTS.md`): members of a group for `membersOf`, promised for after 0.90.0; `#[event]` without a comment; pages without sign-in, for forms; choices in the cells of a `Table`; menus on cards and rows.

**Questions:** none.
