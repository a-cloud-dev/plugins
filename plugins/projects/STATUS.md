# Status of Projects, 2026-12-24

**On the new pair:** SDK ee75d9e, server 73fdd82f, all tests green. Rows of issues use `oneLine` and `hideOnNarrow`; axe finds one kind of fault instead of seven, and that one is in elements. The two faults of 02:45 are not here: files are read through `reader()` and `bytes()`, and a busy action is asked again in `page/act.ts` alone. Our own search fields are gone: every page gives its search to the bar (`page/finding.ts`), pages without a filter find issues there (`41-one-search`, `42-one-search-phone`).

**Now:** the fourth to eighth walk are done (`SCORECARD.md`). Two people at once: a description is not overwritten without a question, and an issue somebody deleted no longer takes the board with it. On a phone the head names the open view and the time sheet shows days and sums. For administrators: a status hands its issues and rules to another one, nothing is deleted without a question, rules can be run now and copied. With the keyboard only: Escape closes an issue, the focus comes back after a dialog, `/` finds the open list. Worth a look in every app: `autoFocus` on the first field of a dialog loses the focus on closing. An export of Jira now brings its numbers, sprints, versions, links, dates and logged time. Found on the way and worth a look in every app: `IN (SELECT cast(jsonb_array_elements_text($1) AS bigint))` makes PostgreSQL read the whole table, `= ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))` uses the index; and no page called `watch`, so nobody saw the work of others without loading again.

**New with the pair:** the development panel (`43-development`): GitHub, Gitea, Forgejo and GitLab report branches, commits, pull requests, builds and deployments, rules start from them, and rules send web requests to entered servers. **Correction:** the score card said open issues go to another release when one is released. That was never built, which the ninth walk found; it is built now, with a page per release (`44-release`). I then searched for a test behind some thirty of its other claims, not behind every word: "move an issue" is equal, not better, since Jira leads on from old keys too; two lines without a test got one.

**Tenth walk**, as somebody who leads several teams: a plan has a summary now (`46-plan-summary`).

**Next:** the rest of the score card against the tests, then the worst lines (templates, list cells). Of the first walk three points wait for elements (menus on cards and rows, a floating bar).

**Waits for** (since 2026-12-23, all in `CORE-REQUESTS.md`): the language of a person (`me().language` is still empty on 73fdd82f, so every refusal is English); members of a group for `membersOf`; `#[event]` without a comment; pages without sign-in, for forms; choices in the cells of a `Table`.

**Questions:** none.
