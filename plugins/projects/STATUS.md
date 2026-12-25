# Status of Projects, 2026-12-25: round done

**Now:** version 3.6.3, **on 0.93.1** (SDK 8abe0cf, server 335dd949); 326 server tests, 177 page tests, `verify`, `check` and `build` are green. What broke: nothing. Walked in a real browser: every page at 375, 768 and 1440 px, and two people at once, one on a phone (create, open, comment, change, seen by the other without a reload). The three exceptions for comments are gone. The walk showed two faults of ours, mended: a rule told people of their own change, and Escape threw away an issue half written.

**Still worse than Jira, honestly:** (1) templates: 65 of ours in nine areas, Jira shows at least 70, several of them for the same kind of work; (2) 2,000 issues on a board, Jira 5,000; (3) lines between the issues of a plan's board; (4) `membersOf` in queries; (5) choices in the cells of the list; (6) forms for people without an account; (7) no answers from chat, no mail in.

**Since the last review:** nothing is sent twice on a slow line (3.2.2); a change that fails says why, and what was written stays (3.2.3); today is the day where the person is (3.2.4); a very long title no longer stops the list and the search (3.2.5, how in `SCORECARD.md`); twelve more templates (3.3.0); a branch is created on GitHub, GitLab, Gitea or Forgejo from the issue (3.4.0): new in `plugin.toml` are `[fetch]` for api.github.com and gitlab.com, three `[secrets]` and `[servers.code]`, so an administrator is asked once; a board shows 2,000 issues instead of 1,000 (3.5.0); twenty more templates, chosen by area, whose examples show every type (3.6.0); an issue opens beside a board of 2,000 in 0.5 s instead of 1.4 s (3.6.1); the two faults above (3.6.2). **Speed with much data** (12:08) is measured, table in `SCORECARD.md`: 20 of 24 pages at 101 ms or less over 10,000 issues; a board of 2,000 went from 302 to 187 ms (3.6.3).

**For the platform:** nearly half of the 98 to 251 queries of a page are one and the same question of the connection pool, last paragraph of `CORE-REQUESTS.md`. `core-fix/select-focus` is new, one line and its test: after a choice or Escape in a `Select` the keyboard was lost, in every app. Of our list three faults are gone with 0.93.1; still there is one line that concerns every app: a title of a person above 200 letters stops a page.

**Next:** `membersOf` as soon as `directory::members` is named. Not tried: a real screen reader, Firefox and WebKit.

**Waits for** (since 2026-12-23, in `CORE-REQUESTS.md`): more than 2,000 cards on a `Board` for (2), members of a group for (4), pages without sign-in for (6), choices in the cells of a `Table` for (5), lines on a `Board` for (3).

**Questions:** none.
