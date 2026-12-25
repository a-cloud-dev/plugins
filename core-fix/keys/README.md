# core-fix/keys

Three faults of the platform, one commit each. 0001 and 0002 are on a.cloud 4e3818f9 and taken; 0003 is on `platform2/core-fixes` ac2ea981 (`git am core-fix/keys/0003*.patch`). Only `server/resources/js` and `docs/feature-map.toml` change; no Rust, no contract, no right.

## 0001: the focus is lost after Enter in a cell of a `Table`

**Cause:** `useCommitting` saves by leaving the field, so after Enter the focus was on the body.

**Now:** Enter saves and goes to the same column of the next row that has a field, its text selected as with Tab; Shift and Enter goes up. In the last row it saves and stays. Rows without a field in that column are passed over. Fields outside of a table behave as before (`onEnter` is only set by the cell).

**Not changed:** Escape in a cell still leaves the field, and its focus.

## 0002: Enter in a `SearchField` inside a `Form` loads the page again

**Cause:** `SearchField` was a `<form>` of its own. A form inside a form is not allowed; Chromium does not let its `submit` rise past the outer form, so React never hears of it, nobody prevents it, and the browser loads the page again. What was filled in is lost. `stopPropagation` does not help: it was tried first, passed in happy-dom and failed in Chromium.

**Now:** a `div role="search"` that answers Enter itself, in every place. Enter while a letter is being composed is left alone, `mod+enter` still sends the form around it.

## Run

- Red first: the three new tests of 0001 and the one of 0002 on the code before.
- `vitest run`: 267 files, 1410 tests. `tsc --noEmit`, `eslint . --max-warnings 0`, `cargo xtask verify` (17 of 17).
- Chromium: 0001 in the list of Projects over 10,000 issues, 60 rows down and 40 up, one request per changed value and none for an unchanged one; 0002 on a small page with the real `SearchField`, before (page loads again) and after.
- Playwright, Chromium: `e2e-plugins` `pagesearch` and `late` (15), `e2e/files` search (1).

## Not run

- `cargo fmt`, clippy and the Rust tests: no Rust file changed.
- Firefox, WebKit, a real phone keyboard.
- The other suites of Playwright.

## 0003: Enter in the line for a new row (`QuickEntry`) inside a `Form` loads the page again

**Cause:** the same as 0002; the line under a `List`, a `Table` and a column of a `Board` was a `<form>` of its own. Seen in Chromium before the change: the page loads again and nothing is added.

**Now:** a `div` whose field answers Enter. When Enter counts is said once, in `ui/hooks/plainEnter.ts`, and `SearchField` uses it too. Three older tests sent the form by hand; they press Enter now.

**Run:** the new test and the three changed ones red first (four red); `vitest run` 267 files, 1411 tests; `tsc --noEmit`; eslint; `cargo xtask verify` 17 of 17. Chromium: a small page with the real `QuickEntry` in a form, before and after; two rows one after the other in the backlog and on the board of Projects, no load, the field is empty and keeps the focus. Playwright `e2e-plugins` `pagesearch` and `kept` (9): `kept` ran out of time in the last round only because the example plugins were not built.

**Not run:** Rust tests, clippy, `cargo fmt` (no Rust changed), Firefox, WebKit, a real phone keyboard.
