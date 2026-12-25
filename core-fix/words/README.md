# core-fix/words

One fault of the platform, one commit, on `platform2/core-fixes` ac2ea981 with `core-fix/keys` 0003 and `core-fix/unsaved` 0001 and 0002 before it (`git am -3`). Only `server/resources/js` and `docs/feature-map.toml` change; no Rust, no contract, no right.

## Words an app has not heard yet are lost without a question

**Fault:** somebody writes a comment in a `RichText` with `onSave` and presses a link of the app: the comment is gone, nobody asked. The same when the app is updated meanwhile, and there also with half a title in the line for a new row.

**Cause:** these words are held by the platform until they are saved. The app does not know of them, so it cannot say `unsaved`, and neither the guard of the page nor `holdsWork` looked at them.

**Now:**

- `RichField` and `QuickEntry` say with `useWritten` that something is written in them; `remote/host/words.ts` keeps that for each session.
- Leaving the page asks, in the words there are already, also when the app never says `unsaved`. An editor that was only opened, or is empty again, asks nothing.
- An update waits until the words are saved or given up. It also waits until the app has heard what was saved and its request is answered: otherwise the comment would go down with the old session.

| Seen in a real a.cloud with Projects, app updated, looked at after 75 s | `unsaved` alone | with this patch |
| --- | --- | --- |
| Comment | lost | kept |
| Description | lost | kept |
| Line for a new row | lost | kept |
| A page nobody writes on | new | new |

A comment saved while the update waited: the page is new 0.4 s later, the comment stands there and on the server, and leaving after that asks nothing.

## For you to decide

- Half a title in the line for a new row now asks as well. It would be lost, but some may find that much for one line.
- The guard asks for the whole page. A visit that only changes the address of the same page, like another filter, asks too, as it does with `unsaved` today.

## Not mended

- Escape and "Cancel" in such an editor still throw the words away without a question.
- A field that saves when it is left, like a cell of a `Table`: leaving saves it, but an update in the moment of typing still takes it. Read, not tried.
- An editor with `onSave` inside a `DockWindow` is not watched.

## Run

- Red first: four of the five tests in `words.dom.test.tsx`; the fifth guards an editor that was only opened.
- `vitest run` 274 files and 1435 tests, `tsc --noEmit`, `eslint . --max-warnings 0`, `cargo xtask verify` 17 of 17, together with the other patches of `core-fix/*` but `agenda`. On its own base: `tsc` and the tests in `remote`.
- Playwright, Chromium: `e2e-plugins` `leaving`, `updates`, `kept`, `late`, `pages`, `presses`, `parts` (63).

## Not run

- Rust tests, clippy, `cargo fmt`: no Rust changed.
- Firefox, WebKit, a real phone, other apps than Projects.
