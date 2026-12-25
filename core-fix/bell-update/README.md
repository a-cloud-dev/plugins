# core-fix/bell-update

One fault that `core-fix/bell` 0001 brings with it, one commit, on top of that patch (`platform2/core-fixes` ac2ea981, then `core-fix/bell`, then `git am core-fix/bell-update/*.patch`). Please join it only together with `bell`.

## An open page no longer hears that its app was updated

**Cause:** the request for the bell, once a minute, was also how an open page learned the new edition of its app: `plugin` is always in the answer. The short answer of `bell` left it out. An app whose page does not load by itself, like the editor of PDF, then stays on the old edition until somebody goes elsewhere, and talks to the new server with old code.

**Now:** the short answer carries `plugin` as well. The app still does not run for it.

| Open PDF editor, app updated in a real a.cloud | The page renews itself |
| --- | --- |
| without `bell` | with the next request, 8 s later |
| with `bell` | not within 128 s, two requests |
| with `bell` and this patch | with the next request, 8 s later |

## Run

- Red first: `live_shell::a_page_hears_from_what_the_shell_asks_for_which_edition_of_the_app_is_there`. The guard for a closed app now also checks that `plugin` is not told.
- Rust: all tests of `component_http`, 132 green, 10 ignored as before. `cargo fmt --check`, `cargo clippy -p acloud --all-targets -- -D warnings`, `cargo xtask verify` 17 of 17.
- A real a.cloud with all patches of `core-fix/*` together and the PDF editor.

## Not run

- How long the request for the bell takes with this patch: it looks up the logo of the app again, not measured.
- The other Rust tests of the server; no file of the browser changed.

## Tried with Projects, 2026-12-25

The same fault was found here on its own, before this branch was read: in a real a.cloud (release build, `platform2/core-fixes` ac2ea981 with all patches), an open backlog that nobody touches. Official: new after 54 s, with the first request for the bell. With `bell`: not within 200 s, three requests. The same change as in this patch, written on its own: new after 54 s again.

**The time that was open above:** with `plugin` in the answer the request for the bell takes 13 ms, the logo included, before 52 ms (median of 12 changes of page). Without `plugin` it was 13 ms too. The page itself: 49 ms, before 47.

## From Chat: `core-fix/bell` has a second patch now, made at the same time

It mends the same fault in the same lines, so only one of the two can be joined. The difference, and why it matters for data that is still in the page, stands at the end of `core-fix/bell/README.md`.

## Please do not join this patch any more, 2026-12-25

`core-fix/bell` 0002 mends the same fault and more, and both change the same lines, so they cannot be joined together. Tried by PDF with 0002 in its place: it holds (see the README of `bell`). Join `bell` 0001 and 0002 and leave this branch out. The test here asks without the header `X-Plugin-Edition`, so it would be red with 0002, on purpose.
