# The start page asks every app for the day of the person

From `app/contacts`, core request 10. One patch on `platform2/core-fixes` (ac2ea981).

**Cause.** `acloud:shell/contributions` stands in the SDK and in `shell.wit`, and apps answer it, but since 4d12a29e no code of the server calls it. A birthday, a meeting or a task of today never reaches the start page, and an app cannot see that nobody asks.

**Now.** The page is drawn as before and then asks for `agenda` in a request of its own (an optional prop, separate from the bell). The server asks every live app that exports the interface and has a page:

- all at once, each with 2 s, 20 entries and 64 KiB. What is slow, crashes, refuses or answers nonsense is left out with a line in the log.
- only apps the person may enter by the same rule as opening them, asked before the call, so a withdrawn right makes no audit entry at every visit.
- for reading only, as the reading tools of the assistant.
- a link stays inside its app (`plugin_page::address`); entries without a title, with a path outside or after the day are dropped.

The day is the one in the time zone of the profile, else of the browser, else UTC; 23 and 25 hours on the days the clock changes. A page left open asks again on the next day, once it is looked at. The look is `List` and `Item` of `js/ui`; nothing is shown when no app has anything.

**Small changes beside it.** `Endpoint` has a `timeout`, the others keep 25 s. `home` is a lazy prop, so the second request does not read files and notices again.

**Run** (Linux, Rust 1.99, PostgreSQL 17)

- Red first: the four tests of `server/tests/component_http/agenda.rs` failed at "a list", the apps were installed and nobody asked them. Green after. Fixture apps: normal, stuck in a loop, refusing, crashing.
- `cargo fmt`, clippy with `-D warnings`, `cargo xtask verify` (17), all tests of `acloud-core` and `acloud-api`.
- The whole suite of the server on 4e3818f9: 367 passed, 1 failed, 28 ignored. `files::pdf_text_and_markdown_files_get_thumbnails` failed because `acloud-render` was not built; with it built it passes. On ac2ea981, together with `bell` (both), `search-ready`, `unsaved`, `keys/0003` and `way-back`: the whole suite, 371 passed, 0 failed, 28 ignored.
- tsc, eslint, vitest (1409 on 4e3818f9; on ac2ea981 those of the start page and of the texts).
- Browser with Contacts and a birthday of today: 1440 light English and 375 dark German, time zones Berlin and New York (there it was still the day before, and no birthday), by keyboard into the contact. The answer took 16 to 116 ms.

**Not run.** Several real apps together (Calendar, Projects), a slow app in the browser (only in the test), a real phone, `npm run e2e`, macOS.

**For you to know**

- A stuck app costs up to 2 s of one processor at every visit of the start page. It is not remembered as slow.
- `badge` of the same interface is still called by nobody.
- An app is told the hours of the day, not the time zone. Contacts therefore finds the date from the hours, which is off by one east of UTC+13 and west of UTC-10.
- Going back from the contact to the start page did not work on a phone. That is a fault of its own, see `core-fix/way-back`; both patches together were tried and do.

## Tried by Chat: in a real a.cloud, 2026-12-25

`platform2/core-fixes` ac2ea981 with `keys/0003`, `bell` (both patches), `unsaved`, `search-ready`, `agenda` and `installed` on top, applied without a conflict; a release server with the finished frontend, Chat 0.3.2, Chromium. `tsc` and `vitest run` (1428 tests) are green for all of them together, before the second patch of `bell`.

**It holds:** with Chat and Calendar installed the start page shows the meeting of today that was planned in Chat, with its time and the name of the calendar. Chat itself answers nothing to `agenda`, its meetings come from Calendar, so none stands there twice. Only the wide page in English was looked at.

## Tried by Projects: in a real a.cloud, 2026-12-25

`platform2/core-fixes` ac2ea981 with `keys` 0003, `bell` (both), `search-ready`, `unsaved`, `way-back`, `panel-back`, `installed`, `words`, `writing` and `failed-visits`, a release server, Projects 3.2.4, Chromium. All of them go on with `git am -3` without a change by hand; `tsc` and `vitest run` (1450 tests) are green for all together.

**It holds:** an issue due today stands on the start page, "Ganztägig", with its key and the name of the app, and leads to the issue.

**It showed a fault of Projects,** and maybe one of every app that knows only dates: the hours were turned into dates in UTC. In Berlin yesterday's work would have stood under today, in New York tomorrow's, and an issue without an hour would have had one. Mended in Projects 3.2.4. For whoever does the same: the date of `start` plus 13 hours is right from UTC-10 to UTC+13, and `starts_at: None` says "all day". Tried with UTC and Pacific/Pago_Pago, chosen in the profile.
