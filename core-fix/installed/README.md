# core-fix/installed

One wish (CR 41 of Chat), one commit for a.cloud on `platform2/core-fixes` ac2ea981 (`a.cloud/`) and one for the SDK on 711f257 (`sdk/`). They belong together.

## An app learns whether an app it names is installed

**Cause:** a call to an optional app answers `Unavailable` when the app is missing and also when it is down for a moment. A page could not tell the two apart, so it spoke of an app that nobody has, or was silent about one that is broken.

**Now:** `acloud:platform/peers` has one function, `is-installed(plugin) -> result<bool, error>`; in a plugin `acloud::peer::is_installed("calendar")?`.

- It reads the live members of the generation in one query and does not run the other app.
- It tells only about names under `optional` or `listens` of `[peers]`. Any other name is `Invalid`, "the plugin does not name this app under peers", whether that app exists or not, so nobody can list what a cloud has.
- An app that is switched off counts as not installed.
- The interface needs no grant, like `log` and `transactions`: the administrator has already seen the names under `[peers]`.
- In a test of a plugin an app is there as soon as something stands in for one of its functions.

## For you to know

- The answer is about the cloud, not about the person: an app can be installed and still be closed to whoever asks. A call then answers as before.
- `acloud-plugin` writes an optional app into the manifest only when one of its functions is really called. Asking alone for an app that is never called is `Invalid`.
- The contract gets a new interface, so the level of the SDK has to rise with the pair. I left the number to you.

## Run

- Red first: the three tests in `crates/platform/tests/suite/peers.rs`. With the check of the names taken out, exactly `nothing_is_said_about_an_app_the_plugin_does_not_name` turns red.
- a.cloud on ac2ea981: all tests of `acloud-core` and `acloud-platform`, and all of `component_http` (129 green, 10 ignored). `cargo fmt --check`, `cargo xtask verify` 17 of 17.
- SDK: the whole `cargo test`, 72 suites, `cargo fmt --check`, clippy for `acloud` on `wasm32-unknown-unknown`.
- Applied on top of `bell`, `unsaved`, `search-ready`, `agenda` and `keys/0003` without a conflict; a release server of all of them ran Chat with two people.

**Red here, and red without this patch too:**

- `vectors::a_stale_vector_row_of_a_moved_or_deleted_document_never_leaks` on ac2ea981: "this node cannot be shared". Worth a look, it is a test about what must not leak.
- `walls::without_the_parser_a_login_reaches_nothing_outside_its_schema`: my PostgreSQL has no role `acloud`, so `SET ROLE acloud` fails with 22023 instead of 42501.
- SDK `stack::local::tests::a_cluster_keeps_its_rows_and_stops_when_dropped`: PostgreSQL does not start as root.
- Clippy with `-D warnings` complains about `crates/platform/tests/suite/people.rs:35`, and in the SDK about `acloud-cli/src/dev/session.rs:237` and `acloud/tests/services.rs:251`. None of these files is in the patches.

## Not run

- A real plugin that calls `is_installed` on a real a.cloud: only the test guest of `acloud-platform` and the SDK's own tests do. Chat will be the first with the next pair.
- The other tests of the server, and the frontend: nothing in it changed.
