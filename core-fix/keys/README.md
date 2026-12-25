# core-fix/keys

Two faults of the platform, one commit each, on a.cloud 4e3818f9 (`git am core-fix/keys/*.patch`). Only `server/resources/js` and `docs/feature-map.toml` change; no Rust, no contract, no right.

## 0001: the focus is lost after Enter in a cell of a `Table`

**Cause:** `useCommitting` saves by leaving the field, so after Enter the focus was on the body.

**Now:** Enter saves and goes to the same column of the next row that has a field, its text selected as with Tab; Shift and Enter goes up. In the last row it saves and stays. Rows without a field in that column are passed over. Fields outside of a table behave as before (`onEnter` is only set by the cell).

**Not changed:** Escape in a cell still leaves the field, and its focus.

## 0002: Enter in a `SearchField` inside a `Form` loads the page again

**Cause:** `SearchField` was a `<form>` of its own. A form inside a form is not allowed; Chromium does not let its `submit` rise past the outer form, so React never hears of it, nobody prevents it, and the browser loads the page again. What was filled in is lost. `stopPropagation` does not help: it was tried first, passed in happy-dom and failed in Chromium.

**Now:** a `div role="search"` that answers Enter itself, in every place. Enter while a letter is being composed is left alone, `mod+enter` still sends the form around it.

**Worth a look:** `QuickEntry` (the line "add" of a `List` or `Table`) is also a `<form>` and should fail in the same way inside a `Form`. Read, not tried, not changed.

## Run

- Red first: the three new tests of 0001 and the one of 0002 on the code before.
- `vitest run`: 267 files, 1410 tests. `tsc --noEmit`, `eslint . --max-warnings 0`, `cargo xtask verify` (17 of 17).
- Chromium: 0001 in the list of Projects over 10,000 issues, 60 rows down and 40 up, one request per changed value and none for an unchanged one; 0002 on a small page with the real `SearchField`, before (page loads again) and after.
- Playwright, Chromium: `e2e-plugins` `pagesearch` and `late` (15), `e2e/files` search (1).

## Not run

- `cargo fmt`, clippy and the Rust tests: no Rust file changed.
- Firefox, WebKit, a real phone keyboard.
- `e2e-plugins/kept.spec.ts`: its two tests ran out of time here before the example plugins were built; not run again, and not compared with the code before. The other suites were not run.
