# Status of Projects, 2026-12-24

**Now:** on the pair without apps in the core, SDK 4413667 and server 805397b1. Nothing here used what is gone; all tests are green, and the slowest page over 10,000 issues has a median of 74 ms, 87 before. A page with something unsaved asks before it is left (`55-asks-before-leaving`). My server delivered an interface of kit 0.83 until 15:38; the main pages were looked at again with 0.87 and are fine.

**Done since the last review:** rules delete issues, run at a chosen hour and are called by other services (`54-rule-at-an-hour`); own fields can be changed and have four more kinds (`53-edit-a-field`); steps of a workflow ask for a query, chosen people or a second pair of eyes (`52-step-conditions`); the versions a bug was found in and how an issue ended (`49-resolution`); a saved filter that tells on chosen mornings what it finds (`48-subscribe`). What was found on the way stands in `SCORECARD.md`.

**Next:** the rest of the score card against the documentation of Jira, then its worst lines (list cells, plan over several projects).

**Waits for** (since 2026-12-23, all in `CORE-REQUESTS.md`): members of a group for `membersOf`, promised for after 0.90.0; `people()`, who may see a thing, named for 0.90.0; `#[event]` without a comment; pages without sign-in, for forms; choices in the cells of a `Table`; menus on cards and rows.

**Questions:** none.
