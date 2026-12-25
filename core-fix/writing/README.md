# core-fix/writing

One fault, one commit, **on top of `core-fix/words`** (`platform2/core-fixes` ac2ea981, then `keys` 0003, `unsaved`, `words`, then this one, each with `git am -3`). `words` keeps what the platform holds and the app has not heard; this one keeps the cursor of whoever writes in any field, what `words` names as "not mended". It is the proposal of Mail in the README of `unsaved`. Only the frontend, its tests and `docs/feature-map.toml` change; no Rust, no contract, no right.

## An update of an app takes the cursor away from whoever writes in a plain field

**What a person notices,** in a real a.cloud with Contacts, 280 words without a pause, the app updated meanwhile, with `unsaved` and without this patch:

| Where | Without | With |
| --- | --- | --- |
| Notes in the form of a new contact | the cursor jumps to "First name", 110 words land there | all words in place, the cursor stays |
| Note on the page of a contact | the note is gone, the rest is taken as shortcuts of the page | all words in place, the cursor stays |

**Cause:** the page is renewed as soon as nothing says `unsaved`. An app that saves by itself, or keeps drafts and therefore does not want to ask before leaving, never says it, or only between two pauses.

**Now:** an update also waits

- while the cursor is in a field in which somebody has written, up to a minute after the last letter,
- then 0.3 s, so that what is saved on leaving the field is on its way; from there on `words` waits for the answer.

A page with a text that several people share (`RichText session`) is renewed at once, as before: its room is closed, and `unsaved` 0002 brings the cursor back there.

**A price:** a page stays on the old edition up to a minute longer than before while somebody writes. After that minute the cursor is lost as it was.

## Run

- Red first: `updated.dom.test.tsx`, and in Chromium `updates.spec.ts`, "whoever writes in a plain field ...", against the finished build. The browser found what vitest did not: an answer of the server right after leaving the field made the page forget to renew itself; that has its own test now.
- One test of `words` expects something else now, "half a row in the line for a new one outlives an update": after Enter the cursor stays in the line for the next row, and the update comes when the line is left, not at the Enter.
- `vitest run` 273 files, 1433 tests; tsc, eslint.
- `e2e-plugins` in Chromium: `updates`, `leaving`, `kept`, `pages`, `parts`, `late`, `presses`, 57 passed.
- With `bell` (both), `search-ready`, `unsaved`, `keys`, `agenda`, `way-back`, `panel-back` and `words` it applies without a change by hand; together 1443 tests of vitest, tsc, `cargo xtask verify` 17 of 17.
- A real a.cloud with all of these together, release build, Contacts 0.3.2, 1440 px: the table above. The update came 0.3 and 0.4 s after the field was left, and the note of the contact was saved.

## Not run

- Mail with this patch, its pauses of 1.5 s above all. The field of a mail is an editor of a.cloud, not a plain field; it is counted, but tried only in code.
- Fields inside a `Surface` (an app's own drawing): what is typed there is not seen, such a page has to say `unsaved`.
- Firefox, WebKit, a phone, Japanese or Chinese input.

## Tried by Projects: in a real a.cloud, 2026-12-25

All patches of `core-fix/*` together (`bell` with both, not `bell-update`), a release server, Projects, Chromium. Five pages at once, 230 letters typed into each without a pause while the app was updated, 84 s from the update to the last letter.

| Field | Letters | Cursor |
| --- | --- | --- |
| Title in the dialog for a new issue | all | stays |
| Name in the dialog for a goal | all, up to its limit of 200 | stays |
| Title of an issue | all | stays |
| Comment (`RichText` with `onSave`) | all | stays |
| Search of the app | all | stays |

Also: a comment sent while the update waited was on the server, and the new edition came 0.4 s later. A page nobody touched had it after 54 s. After saving, leaving the page asks nothing.
