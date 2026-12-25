# core-fix/spoken

Five faults, one commit each, **on `platform2/core-fixes` 335dd949 with `core-fix/select-focus` applied first**, `git am -3`. The first edition of 12-25 was made for 3b6c7207 and no longer applied; the compact `Select` is gone from commit 1 because `select-focus` mends it. Found when Contacts was walked with the keyboard alone and what is said was read along. They touch every app. Only the frontend, its tests and `docs/feature-map.toml` change; no Rust, no contract, no right, no app named.

| | What a person notices | Cause | Now |
| --- | --- | --- | --- |
| 1 | After a value is chosen in a `Select` that is a field of a form, or the window of commands closes, the keyboard starts at the top of the page | the menu was told not to give the focus back, the window never did | both give it back |
| 2 | A row is deleted, a button is switched off while it works, a page opens: the keyboard is nowhere | the browser drops the focus with its element | it goes to what stands beside it, else to the content; never into a text field, on a new page to its content |
| 3 | A page that opens, and how much a search found, is not said | visits do not load the page, so the browser says nothing | one polite place says the title 0.3 s after the visit, if it changed; the first page is left to the browser |
| 4 | "Pia Holm Pia Holm": a name is said twice, in the row and in "Select ..." | the picture carries the name that stands beside it | a picture is silent when the text beside it says its name |
| 5 | A message with "Undo" stays for 8 s on the next page, where its button does nothing | the message outlives its element | with a button it goes with its element; without one it stays to be read |

## Run

- Each red first, then green.
- `vitest run` 283 files, 1494 tests, on 335dd949 with `select-focus`; tsc, eslint, `cargo xtask verify` 17 of 17.
- All of `e2e-plugins` in Chromium, 122 passed, on the same state.
- The first edition, on 3b6c7207, in a real a.cloud with this frontend and Contacts 0.3.4, 1440 px, English: new contact, rows added and taken away, a kind chosen, save, edit, cancel, delete with its question, undo, search, compare, merge, put aside, restore. The keyboard keeps its place everywhere. Five pages at 375 px in German; axe finds nothing.

## Not run

- The walk in a real a.cloud with this second edition; only the tests above.
- A real screen reader. What is said was read from the accessibility tree and the live region of Chromium.
- Firefox, WebKit, a phone in the hand.
- Any other app on a real server. Look at 2 first there: an app that sets the focus itself when it takes a row away should win, because the keeper only acts when nothing has the focus; that is tested, not tried.
- The five one by one in the browser; the commits build on each other in this order.

## Left as it is

A side panel that opens beside the page neither takes the keyboard nor is said.
