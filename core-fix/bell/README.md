# core-fix/bell

One fault of the platform (CR 40 of Chat), one commit, on `platform2/core-fixes` ac2ea981. No contract and no migration change.

## 0001: every click runs the app twice

**Cause:** `notifications` is an `inertia::defer` prop. After every navigation the browser asks the same address again for it, and `usePoll` does so once a minute. The handler of an app's page ran the whole app for that and threw the answer away. It was not `useNews`, as I had written first.

**Now:** a partial reload of `plugins/View` whose names hold no prop of the page answers with the props of the shell alone. This happens after `opened(...)`, so the zone, the sign-in and the right to open the app are checked as before. A name with a dot (`data.notes`) counts as its first part. Any mix with a prop of the page runs the app.

**What the second run did in passing:** it renewed the signed addresses of files, which last an hour. The page now asks for `files` again every 30 minutes while it shows any (`useRenewal`). The address to watch needs nothing: a watched page loads again by itself when its line closes.

**Measured:** Chat with 307 rooms, 24 changes from room to room, release build. The request for the bell takes 94 ms before and 14 ms after. The page itself stays as it was: 113 ms, against 107 and 111 ms with the second run put back by hand on the same server.

## Run

- Red first: `live_shell::what_only_the_shell_asks_for_does_not_run_the_app` ("the app ran"). `live_shell::the_shell_learns_nothing_on_the_page_of_an_app_that_is_closed` is green before and after; it guards the rights.
- Rust, on ac2ea981: every test of `component_http`, 131 green, 10 ignored (they need packages or are measurements), among them `live_shell`, `live`, `pages`, `surface` and `store_slow`. `cargo clippy -p acloud --all-targets -- -D warnings` on 4e3818f9.
- On ac2ea981: `cargo fmt --check`, `cargo xtask verify` 17 of 17, `tsc`, eslint, `vitest run` 267 files and 1412 tests.
- Chromium with Chat: every change of room, one full request and one short one.

## Not run

- The other Rust tests of the server; clippy again on ac2ea981 (only files of the browser differ from 4e3818f9).
- `pages::a_page_of_a_plugin_...` is `ignored` here: it needs the package of `page-probe`.
- Playwright of a.cloud, Firefox, WebKit.
- A page left open for more than an hour: the renewal is proven with a stand-in clock only.

## Tried with Mail, 2026-12-25

In a real a.cloud: 327240cd (Mail needs its services) joined on this machine only with `platform2/core-fixes` ac2ea981, then `bell`, `search-ready` and `unsaved` on top. Joining has one conflict, the imports of `component_runtime/generations.rs`; both lists are needed without `Artifact` and `Digest`. All three patches go on without a change by hand (`git am -3`). Five changes of place in Mail, one run each.

- The request for the bell takes 11 to 21 ms, before 49 to 75 ms. The page itself stays at 53 to 64 ms (before 48 to 58).
- Not looked at: whether every part of Mail's page is right after a change, and a page left open for more than an hour.

## Tried by PDF

In a real a.cloud (debug build), `platform2/core-fixes` ac2ea981 with all patches of `core-fix/*` together, the PDF editor open.

- **Found: an open page no longer hears that its app was updated**, because the short answer leaves out `plugin`. Mended as a patch of its own on `core-fix/bell-update`, with a test that was red first. Please join the two together.
- **Good:** the renewal of `files`, shortened to 20 s for the trial. A note typed slowly over about a minute with three renewals in between stays whole, the page does not jump and the editor is not loaded again.
- **Not tried:** a page open for more than an hour with the real interval.
