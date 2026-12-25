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
