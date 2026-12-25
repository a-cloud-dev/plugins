# `pages::wants`: a handler asks which properties are wanted

One patch for the SDK, on 8abe0cfa. a.cloud needs none.

## The fault

A visit with `only`, and every change of something that was watched, ask for a few properties. The SDK knows which (`Visit::only`), but does not tell the handler. The handler reads the whole page, and `pages::only` throws most of it away. So one changed comment makes every open page read its tree, its frame and its links again, and each letter in a search reads the lists of all filters.

## The patch

```rust
labels: if pages::wants("labels") { known_labels()? } else { Vec::new() },
```

- `pages::wants(property)` is true for an ordinary visit, and in a partial one for what was named. Nothing changes for whoever does not call it: what was not named is still thrown away afterwards, so an empty value left there never reaches a page.
- In a test, `app.visit_only("/", &["notes"])` loads some properties again. Until now a test could not do that at all.
- Guide and changelog are in it.

## What it brings, measured with the wiki

13,282 pages, one of them with 1,000 comments, a real browser, release build of a.cloud 335dd949, PostgreSQL 16, 4 cores shared with the browser. The middle of 21 calls in milliseconds, a member, before and after:

| Loaded again | before | after |
| --- | --- | --- |
| Search while typing, no hit | 85 | 57 |
| Search while typing, a word on 10,000 pages | 95 | 104 |
| Tree after a page was made or moved | 84 | 52 |
| Page after a change of text or comments | 96 | 71 |
| Editor after another one's change | 83 | 41 |
| Several pages at once, typing | 62 | 37 |
| News on the start page | 73 | 33 |

From key to answer in the search field, 16 words typed by the administrator: 116 before, 80 after. The two runs were ten minutes apart on a machine that varies by up to a quarter. The search for the very frequent word is within that; its one large query stays the same.

## Run

- The new test `tests/wanted.rs` is red when `handle` does not keep the names.
- The tests of the workspace, `cargo fmt`, clippy of `acloud` without warnings, also for wasm32. Red here with and without the patch: `a_cluster_keeps_its_rows_and_stops_when_dropped`, which starts a PostgreSQL of its own.
- A plugin with it runs on an unchanged a.cloud 335dd949.

## The wiki's half

`wiki/0001-….patch` uses it, on `app/wiki`. Its test loads every property of 14 pages alone and compares it with the whole page, so nothing can be left out by mistake. It joins once a named pair holds `wants`.
