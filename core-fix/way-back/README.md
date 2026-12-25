# Back on a phone never leads out of an app

Found with Contacts while trying `core-fix/agenda`. One patch on `platform2/core-fixes` (ac2ea981).

**Fault.** At 375 px, in any app whose list or header has a way back (`ListColumn open`, `AppHeader onBack`): open a contact, press back, back, back. The person goes round between the list and the contact and never reaches the start page. A contact opened from the start page leads to the list, not back to the start page.

**Cause.** `useWayBack` put an entry of its own into the history for everything that is open, also when the app had opened it with a new address. Back took that entry, told the app, the app visited its list, and a visit is a new entry. So every step back added one forward.

**Now.** Only what was opened without a new address holds an entry of its own (a list that changes nothing but its state). What has an address is left to the browser: back goes to where the person came from. The arrow in the bar works as before and tells the app. An app that asks about unsaved things still asks, that has its own guard.

**What changes for an app:** its `onBack` is no longer called by the back button of the browser when the thing has an address. An app that did more in `onBack` than visit its list would notice.

**Run**

- Red first: `column.dom.test.tsx`, "back leads out of an app that was opened at one of its things"; and in Chromium `presses.spec.ts`, "the browser leads from what is open back ...", now with one more step back: before it stood on `/talk/Jonas` again, now on `/talk/Lea`.
- On ac2ea981: `cargo xtask verify` 17 of 17, tsc, eslint, vitest 267 files and 1413 tests.
- `e2e-plugins` in Chromium on the mock: `presses`, `leaving`, `kept`, `pages`, `pagesearch`, `parts`, `late`, 59 passed.
- Release build together with `core-fix/agenda` and Contacts 0.3.1, 375 and 1440 px: start page, list, contact, back, back stands on the start page in both widths.

**Not run.** Firefox and WebKit, a real phone, the other files of `e2e-plugins`, Chat and Mail in a browser. No Rust was touched, so no Rust tests but `verify`.

**Not mended, read in the code only:** `SidePanelPart` does the same with a panel that covers the page of a phone. An app that opens its panel with an address (`linked`) and closes it with a visit should show the same fault. I have no such panel to prove it with.

## Tried by Chat, 2026-12-25

In a real a.cloud (release build, `platform2/core-fixes` ac2ea981 with all patches of `core-fix/*` except `bell-update`), Chat 0.3.3, Chromium. At 375 and 1440 px: start page, Chat, a conversation, its details, then back each time. It leads to the conversation, the list and the start page in both widths, without going round.
