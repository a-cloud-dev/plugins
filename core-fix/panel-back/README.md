# core-fix/panel-back

What `core-fix/way-back` had read in the code but could not prove, for `SidePanel`. One commit, on `platform2/core-fixes` ac2ea981 and then `core-fix/way-back`, whose `useOpenedInPlace` it uses. Only `server/resources/js` and `docs/feature-map.toml` change.

## Back on a phone never leads past a panel that has an address

**Fault, seen with Projects at 375 px, with and without `way-back`:** calendar, board, press a card, back, back, back: the person stays on the board for ever.

**Cause:** the panel put an entry of its own into the history. Back took it and told the app, the app visited its board, and a visit is a new entry.

**Now:** the panel holds such an entry only when it was opened without a new address. `useInPlace` in `remote/host/inPlace.ts` says so for the list and the panel.

| Calendar, board, card, then back | Leads to |
| --- | --- |
| before | board, board, board |
| now | board, calendar, plan |

**What an app has to do:** say `linked` on a panel that has an address. Without it a page opened at that address on a phone closes the panel at once, also when the person came there with the back button. Projects had forgotten it, it is mended there; others may have too.

## Run

- Red first: two of the three tests in `panelBack.dom.test.tsx`; the third guards a panel without an address and was green before.
- `vitest run` 273 files and 1430 tests, `tsc --noEmit`, `eslint . --max-warnings 0`, `cargo xtask verify` 17 of 17, all together with the other patches of `core-fix/*`. On `way-back` alone only that it applies.
- Playwright, Chromium: `e2e-plugins` `presses`, `leaving`, `kept`, `pages`, `parts` (51).
- A real a.cloud with Projects, 375 px, both ways: back with the panel open, and after closing it with its cross.

## Not run

- Rust tests, clippy, `cargo fmt`: no Rust changed.
- Firefox, WebKit, a real phone, a panel that covers the page at a middle width.

## Tried by Chat, 2026-12-25

In a real a.cloud (release build, `platform2/core-fixes` ac2ea981 with all patches of `core-fix/*` except `bell-update`), Chat 0.3.3, Chromium. At 375 px the details of a conversation (`?panel=about`): back leads to the conversation, the list and the start page; closing by hand leads to the conversation. Chat had forgotten `linked` too, so the details closed when the page was loaded again. That is mended in 0.3.3.

## Tried with Contacts, 2026-12-25

In a real a.cloud (release build, `platform2/core-fixes` ac2ea981 with `bell`, `bell-update`, `search-ready`, `unsaved`, `keys/0003`, `agenda`, `way-back`, `panel-back`, `words` and `writing`, applied in this order without a change by hand), Contacts 0.3.2, Chromium, one run each.

The history of a contact is a panel without an address. At 375 px: start page, list, contact, history, then back: the panel closes, then the list, then the start page.
