# Status of Projects, 2026-12-24

**On the new pair:** SDK b8509db, server f8849ccf, all tests green. Rows of issues use `oneLine` and `hideOnNarrow`; axe finds one kind of fault instead of seven, and that one is in elements. The two faults of 02:45 are not here: files are read through `reader()` and `bytes()`, and a busy action is asked again in `page/act.ts` alone. The search fields are in `page/page-search.tsx`.

**Now:** the fourth, fifth and sixth walk are done (`SCORECARD.md`). Two people at once: a description is not overwritten without a question, and an issue somebody deleted no longer takes the board with it. On a phone the head names the open view and the time sheet shows days and sums. For administrators: a status hands its issues and rules to another one, nothing is deleted without a question, rules can be run now and copied. Found on the way and worth a look in every app: no page called `watch`, so nobody saw the work of others without loading again.

**Next:** a seventh walk, as a team that moves over from Jira with an export of its issues. Of the first walk three points wait for elements (menus on cards and rows, a floating bar).

**Waits for** (since 2026-12-23, all in `CORE-REQUESTS.md`): the language of a person (`me().language` is still empty on f8849ccf, so every refusal is English); members of a group for `membersOf`; `#[event]` without a comment; servers that an administrator adds; pages without sign-in, for forms; choices in the cells of a `Table`.

**Questions:** none.
