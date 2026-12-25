# core-fix/search-ready

One fault, one commit, on `platform2/core-fixes` ac2ea981 (`git am core-fix/search-ready/*.patch`). It also merges cleanly with `core-fix/unsaved`. Only the frontend, its tests and `docs/feature-map.toml` change; no Rust, no contract, no right.

## The first Ctrl+K takes over 300 ms, and the letters typed meanwhile are lost

**Cause, two parts:** the code of the search was asked for at the first press. That alone was not it: with the code already there it still took 322 ms, because React keeps what was suspended back for about 300 ms before it shows it.

**Now:** the code is loaded while the page is idle, at the latest after 3 s, and drawn without `lazy` and `Suspense`. `ui/readyView.tsx` does that for any view that is prepared before it is asked for. If preparing fails, the next press tries again, and a failure there reaches the error boundary as before.

| First Ctrl+K until the cursor is in the field | Before | After | Later presses |
| --- | --- | --- | --- |
| Home | 322 ms | 26 ms | 14 to 18 ms |
| Files | 325 ms | 26 ms | 18 to 20 ms |

"Before" here is already with the code loaded early. Measured with the mock server on this machine, one run each.

## Run

- Red first: `Overlays.dom.test.tsx` and the browser test in `e2e/keyboard.spec.ts` on the code before. The browser test stayed red with the early load alone.
- `vitest run`: 1414 tests, and 1421 together with `core-fix/unsaved`. `tsc --noEmit`, `eslint . --max-warnings 0`, `cargo xtask verify` (17 of 17).
- Playwright, Chromium: `e2e/keyboard` with its setup (8).

## Not run

- A press before the code is loaded still waits for it; letters typed then can still be lost.
- Safari has no `requestIdleCallback`: there it is a wait of 3 s, not tried.
- clippy and the Rust tests: no Rust file changed.
- Firefox, WebKit, the other suites of Playwright.

## Tried with Mail, 2026-12-25

In a real a.cloud: 327240cd (Mail needs its services) joined on this machine only with `platform2/core-fixes` ac2ea981, then `bell`, `search-ready` and `unsaved` on top. Joining has one conflict, the imports of `component_runtime/generations.rs`; both lists are needed without `Artifact` and `Digest`. All three patches go on without a change by hand (`git am -3`). Chromium, one run each, `harbour` typed with 25 ms between the letters right after Ctrl+K.

- Mail has a search field of its own: the first Ctrl+K goes there, the second to the search of everything.
- Before: the search of everything opened empty, its letters landed in Mail's field ("harbourharbour"). With the patch all letters are in the search of everything.

## Tried with Projects, 2026-12-25

A real a.cloud, release build, all patches of `core-fix/*` together, Chromium, `pier` typed right after the keys with 40 ms between the letters, on three pages. The first Ctrl+K goes to the search field of the app, the second to the search of everything. There: official empty in 3 of 3, all four letters lost; with the patch complete in 3 of 3.

## Tried by Chat: in a real a.cloud, 2026-12-25

`platform2/core-fixes` ac2ea981 with `keys/0003`, `bell` (both patches), `unsaved`, `search-ready`, `agenda` and `installed` on top, applied without a conflict; a release server with the finished frontend, Chat 0.3.2, Chromium. `tsc` and `vitest run` (1428 tests) are green for all of them together, before the second patch of `bell`.

**It holds:** the first Ctrl+K after a load, 4 s after the page stood, once from the page and once from the field for a message inside the surface. "Cleo" typed at once, 25 ms for each letter: all four letters are in the search, none in the message. Not tried: a press in the first seconds, a phone.

## Tried with Contacts, 2026-12-25

In a real a.cloud (release build, `platform2/core-fixes` ac2ea981 with `bell`, `bell-update`, `search-ready`, `unsaved`, `keys/0003`, `agenda`, `way-back`, `panel-back`, `words` and `writing`, applied in this order without a change by hand), Contacts 0.3.2, Chromium, one run each.

On the start page, 4 s after it was loaded, Ctrl+K and `harbour` with 25 ms between the letters: all letters are in the search of everything. In Contacts the first Ctrl+K goes to its own search field, all letters are there too.
