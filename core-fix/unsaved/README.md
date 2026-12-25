# core-fix/unsaved

Two faults of the platform, one commit each, on `platform2/core-fixes` ac2ea981 (`git am core-fix/unsaved/*.patch`). Only the frontend, its tests, its mock server and `docs/feature-map.toml` change; no Rust, no contract, no right.

## 0001: an update of an app takes away what somebody is writing on its page

**Cause:** `sessionFor` kept the old session only for a `DockWindow` with `unsaved`. A `Page` that says `unsaved` was replaced at once.

**Now:** such a page keeps its session, and the update comes as soon as nothing on it is unsaved any more. `unsavedIn` itself is unchanged, because leaving and the kept windows ask it too; `holdsWork` is only for the update.

**Second cause, seen only in the finished build:** the React compiler remembers `sessionFor(plugin)` for the same `plugin`, so after saving nobody asked again and the page stayed old until the next load. `useSession` asks with every change of the session. Vitest runs without the compiler and does not show this; the browser test does. This also covers windows.

## 0002: the shared editor locks itself without a word when its app is updated

**Cause:** `closed` with `updated` set `isClosed`, which nothing drew. Letters not sent yet were dropped on leaving.

**Now:** the page loads itself again, once for each edition of the app. The new editor takes over the unsent letters and the cursor, and has the focus if the old one had it. If the text is still closed after 3 s, a line says that the app was updated and the page has to be loaded again. A text closed by `revoked` now says so too, at once.

`session.ts` was over 300 lines: its types are now in `state.ts`, `sendAtOnce` in `outbox.ts`.

## Run

- Red first: each new test on the code before. The four browser tests in `e2e-plugins/updates.spec.ts` as well, against the finished build.
- `vitest run`: 1417 tests. `tsc --noEmit`, `eslint . --max-warnings 0`, `cargo fmt --check`, `cargo xtask verify` (17 of 17).
- Playwright, Chromium: `e2e-plugins` `updates`, `leaving`, `kept` (17).
- 0001 in a real a.cloud with the PDF editor: half a sentence in a note, the app updated meanwhile, the words still there 70 s later, written to the end and saved; the page renewed itself 1.6 s after that, and the note is complete in the file.

## Not run

- 0002 in a real a.cloud with Wiki: only against the mock rooms of `e2e-plugins`.
- 0002 with a selection instead of a cursor in a browser.
- clippy and the Rust tests: no Rust file changed.
- Firefox, WebKit, the other suites of Playwright.
