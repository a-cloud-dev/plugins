# core-fix/emoji

One wish (CR 6 of Wiki), one commit for a.cloud (`a.cloud/`) and one for the SDK (`sdk/`). They belong together and sit **on top of `core-fix/nav-out`** (`platform2/core-fixes` 3b6c7207, `sdk/core-fixes` 3ec9f0b): both share one line in `level.ts` and the place in `feature-map.toml`.

## An app lets the person pick any emoji

**Cause:** the platform had 24 emojis behind a button that no app could use. The wiki offers six reactions in a menu and a text field for the emoji of a page. Confluence offers all of them.

**Now:** `EmojiPicker` in the kit.

- Without `value` it is a button that adds one, such as a reaction. With `value`, also an empty one, it is a field that shows the emoji and can empty it. `onChange` gets the emoji or `""`.
- 1,898 emojis in nine groups, search by the start of every word in the person's language (a name counts before other words, `grun` finds `grün`), the last eight used first.
- Keys: typing starts at once, Enter takes the first hit, the arrows walk, a letter leads back to the search, Escape closes and gives the focus back.
- `ui/EmojiPicker` itself took the place of the old one with 24, so `MessageInput` has it too. Its tool `emoji` now takes `locale` and `words`; nobody used that tool.

## For you to know

- **Foreign data:** the names and search words come from emojibase-data 18.0.0 (MIT), whose words come from Unicode CLDR (Unicode-3.0). Both are in `NOTICE`. No package was added; `server/scripts/emoji.ts` writes the two lists from an unpacked package. The names of the groups are ours. No pictures: the emojis are drawn by the font of the device.
- The lists load when a picker opens for the first time: 32 KB (English) or 36 KB (German) with Brotli. Nothing is asked from outside.
- Emojis newer than Emoji 15.1 are left out, many devices draw them as an empty box.
- The last ones used are kept in the browser, for all apps together, not in the account.
- No choice of skin tones yet: people and hands come in yellow.
- Level **93**, as in `nav-out`. Version, `UI_LEVEL` and `server/vendor` are untouched, so the new frontend tests need the kit of the pair.

## Run

- a.cloud: all frontend tests (1,463), tsc, eslint, `cargo xtask verify` 17 of 17, with the kit of the SDK patch in `node_modules` and `UI_LEVEL` 93. The test that typing starts at once was red before its fix.
- SDK `ui`: all 283 tests, tsc.
- In a real a.cloud with a copy of the wiki, as a reaction and as a field in a dialog: 1440 px in English by keyboard alone, 390 px by touch, dark and in German. Changing the group is drawn after 10 to 28 ms (385 emojis at most). A search answers in under 20 ms.

## Not run

- `cargo test`, `cargo fmt` and clippy: no Rust file changed.
- The browser tests in `server/resources/e2e-plugins`, a screen reader, and a real phone.
