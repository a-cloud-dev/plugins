# core-fix/nav-out

One wish (CR 12 of Wiki), one commit for a.cloud on `platform2/core-fixes` 3b6c7207 (`a.cloud/`) and one for the SDK on `sdk/core-fixes` 3ec9f0b (`sdk/`). They belong together.

## An entry of the side bar may lead outside

**Cause:** `ListItem`, `Property`, `IconButton`, `Button`, `Tag` and `StatusChip` take an address outside, `NavItem` was refused with "link leaves the plugin". An app whose people keep links to other systems in the side bar could not show them there.

**Now:** `to` of a `NavItem` also takes `https:`, `mailto:`, `tel:` and `sms:`, the same list as the others. `http:`, `javascript:` and `//` stay refused.

- A `https:` address opens in a tab of its own, with `noopener noreferrer`. It is a real link, so a middle click, the keyboard and "copy link" work.
- It does so in the side bar, the strip, the drawer, the bottom bar of a phone and its More menu. The drawer closes.
- An address outside is never fetched ahead when the pointer rests on it.
- `goOutside` and `targetOf` now live once, in `ui/hooks/outside.ts`; `linkOf.ts` had its own copy.

## For you to know

- The new name `NavItem.outside` is set to level **93** in `ui/src/level.ts`. If the pair gets another number, change it there and in the last test of `ui/test/addresses.test.ts`. The version, `UI_LEVEL` and the package in `server/vendor` are untouched, so the two new frontend tests are red until the kit of the pair is in place.
- `addresses.test.ts` used `NavItem` as the example of what is refused. It now uses `http:` for `NavItem`, and `Tabs` for `https:`.
- An entry that leads outside looks like any other, as in the lists. Nothing says that it opens a new tab.

## Run

- Red first: with the new kit and the old frontend the new tests fail, with this patch they pass.
- a.cloud: all 1,452 frontend tests, tsc, eslint, `cargo xtask verify` 17 of 17. For this the kit of the SDK patch stood in `node_modules`, with `UI_LEVEL` 93.
- SDK `ui`: all 281 tests, tsc.
- In a real a.cloud built from both patches, with a copy of the wiki that has such an entry: click and Enter at 1440 px and a tap at 390 px open the tab, without an opener, and the wiki stays where it was.

## Not run

- `cargo test`, `cargo fmt` and clippy in both repositories: no Rust file changed.
- The browser tests in `server/resources/e2e-plugins`.
