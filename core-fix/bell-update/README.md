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
