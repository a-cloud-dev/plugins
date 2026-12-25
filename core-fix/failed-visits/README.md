# core-fix/failed-visits

One fault of the platform, one commit, on `platform2/core-fixes` ac2ea981 (`git am -3`). It needs no other branch. Only `server/resources/js/remote/host/navigate.ts`, its new test and `docs/feature-map.toml` change; no Rust, no contract, no right.

## A change that never arrived counts as saved

**Fault:** the connection breaks, or the server answers with 500, while an app saves with `useVisit`. The platform shows its notice, but the app gets `{}`, which means "no errors". So the app closes its dialog or empties its field, and what was written is gone. In Projects a new goal and a comment were lost this way.

**Cause:** `navigate` listens to `onError` only, which is called for refusals (422). A broken connection and any other status end in `onFinish` alone.

**Now:** the answer is `{ visit: 'failed 0' }` without a connection and `{ visit: 'failed 500' }` (or the status there was) otherwise. That is the form `useCall` has already: `{ call: 'failed 500' }`. The notice of the platform stays as it is.

| Real a.cloud with Projects | before | with this patch |
| --- | --- | --- |
| New goal, connection broken | dialog closes, goal lost | dialog stays, second press saves it |
| New goal, server answers 500 | dialog closes, goal lost | dialog stays, second press saves it |
| Comment, connection broken or 500 | lost | stays in the field (with Projects 3.2.3) |

## For the lead to decide

- **Apps see a new error text.** An app that shows the first error as it is now shows `failed 0`. It should give it words, as for `useCall`. Projects does since 3.2.3; the other apps were not looked at.
- Person and app may now both say it: the notice of the platform and a line in the dialog.

## What ran

- The test first: 4 of 6 red without the change, all green with it.
- On ac2ea981 alone: tsc, eslint of `remote/host`, 514 tests of `remote` and `http`.
- Together with `keys` 0003, `bell`, `search-ready`, `unsaved`, `way-back`, `panel-back` and `words`: 1441 tests of the frontend, tsc, `cargo xtask verify` 17 of 17, 63 browser tests (`leaving updates kept late pages presses parts`), and the table above in Chromium.

## What did not run

Firefox, WebKit, a real phone, the other apps.

## Chat, read in the code only, 2026-12-25

Chat uses `useVisit` for going to a page and never for saving, that all goes through `useCall`. So neither the fault nor the new `failed 0` reaches it. The patch itself was not run with Chat.
