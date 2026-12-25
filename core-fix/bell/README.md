# core-fix/bell

Two faults of the platform (the first is CR 40 of Chat), one commit each, on `platform2/core-fixes` ac2ea981. No contract and no migration change.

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

- The other Rust tests of the server.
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

## 0002: after an update a page begins with old data

**Cause:** every answer carries the edition of the app, also one to a partial reload such as `data.typing`. The page then starts the new edition with the data the old one was loaded with, only the asked part is fresh. In Chat the draft from the first load came back and was saved over the newer one. An app whose data changed its shape would get the old shape.

**And a fault of 0001:** the request for the bell used to bring the new edition to an open page within a minute. With 0001 alone it no longer does, and a page nobody touches stays old. Please take both together.

**Now:** a page of an app says with every visit which edition it shows (`X-Plugin-Edition`, the two digests it already has). If that is not the one in force, the answer is whole: the app runs without `only`, `data` is sent complete, also to the bell. The check of the rights comes before, as always. Without the header nothing changes.

**Measured with Chat:** somebody types 95 letters without a pause, 90 ms each, while the app is updated. Before, the first 45 were gone and an old draft stood behind them. Now 1 to 4 letters are missing, those typed between the last saving and the new page. That rest is not solved here.

**Run**

- Red first: `live_shell::a_page_of_an_older_edition_gets_everything_whatever_it_asks_for`, with the comparison switched off. The test app `gallery` now answers with the `only` it was asked for.
- On ac2ea981 with 0001 and 0002: all of `component_http` (132 green, 10 ignored), `cargo fmt --check`, clippy for `acloud`, `cargo xtask verify` 17 of 17, `tsc`, eslint, `vitest run` (1413).
- Chromium with Chat and the patches of the others on top: the typing above, and an open page that nobody touches hears of the update within a minute.

**Not run:** the other Rust tests of the server, Playwright of a.cloud, Firefox, WebKit, an app whose data really changes its shape.

## 0002 and `core-fix/bell-update`: take one of them

Both mend that an open page no longer hears of an update; they were made at the same time and touch the same lines (`git apply -3` stops with conflicts). They differ in what arrives with the new edition:

- `bell-update` adds `plugin` to the short answer. It costs nothing, but the new page begins with the data of the last whole load, as described above. I read that in its patch; I did not run it.
- 0002 sends everything anew once, and only after an update. The short answer stays without `plugin` as long as the edition is the same, so its test `a_page_hears_from_what_the_shell_asks_for_...` does not hold with 0002.

I would take 0002.

## Tried by PDF: 0002 in a real a.cloud, 2026-12-25

All patches of `core-fix/*` that were there in the night together, 0002 in place of `core-fix/bell-update`, debug build, Chromium.

- **It holds:** an open PDF that nobody touches, the app updated. The next request for the bell, 15 s later, got the whole answer and the page renewed itself at once. The two requests after it, a minute apart each, were short again.
- **It holds with `unsaved`:** a note half written, the app updated, the words stayed for 70 s, were finished and sent; the note is whole in the file and the page renewed itself after it was saved.
- `core-fix/bell-update` is not needed any more, its README says so.

## Tried with Contacts, 2026-12-25

In a real a.cloud (release build, `platform2/core-fixes` ac2ea981 with `bell`, `bell-update`, `search-ready`, `unsaved`, `keys/0003`, `agenda`, `way-back`, `panel-back`, `words` and `writing`, applied in this order without a change by hand), Contacts 0.3.2, Chromium, one run each.

The request for the bell on the pages of Contacts, twelve of them: 9 to 20 ms, about 1 KB. Not compared with a server without the patch.
