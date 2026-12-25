# core-fix/unsaved

Two faults of the platform, one commit each, on `platform2/core-fixes` ac2ea981 (`git am core-fix/unsaved/*.patch`). Only the frontend, its tests, its mock server and `docs/feature-map.toml` change; no Rust, no contract, no right.

## 0001: an update of an app takes away what somebody is writing on its page

**Cause:** `sessionFor` kept the old session only for a `DockWindow` with `unsaved`. A `Page` that says `unsaved` was replaced at once.

**Now:** such a page keeps its session, and the update comes as soon as nothing on it is unsaved any more. `unsavedIn` itself is unchanged, because leaving and the kept windows ask it too; `holdsWork` is only for the update.

**Second cause, seen only in the finished build:** the React compiler remembers `sessionFor(plugin)` for the same `plugin`, so after saving nobody asked again and the page stayed old until the next load. `useSession` asks with every change of the session. Vitest runs without the compiler and does not show this; the browser test does. This also covers windows.

## 0002: the shared editor locks itself without a word when its app is updated

**Cause:** `closed` with `updated` set `isClosed`, which nothing drew. Letters not sent yet were dropped on leaving.

**Now:** the page loads itself again, once for each edition of the app. The new editor takes over the unsent letters and the cursor, and has the focus if the old one had it. If the text is still closed after 3 s, a line says that the app was updated and the page has to be loaded again. A text closed by `revoked` now says so too, at once.

`session.ts` was over 300 lines: its types are now in `state.ts`, `sendAtOnce` in `outbox.ts`.

## Run

- Red first: each new test on the code before. The four browser tests in `e2e-plugins/updates.spec.ts` as well, against the finished build.
- `vitest run`: 1417 tests. `tsc --noEmit`, `eslint . --max-warnings 0`, `cargo fmt --check`, `cargo xtask verify` (17 of 17).
- Playwright, Chromium: `e2e-plugins` `updates`, `leaving`, `kept` (17).
- 0001 in a real a.cloud with the PDF editor: half a sentence in a note, the app updated meanwhile, the words still there 70 s later, written to the end and saved; the page renewed itself 1.6 s after that, and the note is complete in the file.

## Not run

- 0002 in a real a.cloud with Wiki: only against the mock rooms of `e2e-plugins`.
- 0002 with a selection instead of a cursor in a browser.
- clippy and the Rust tests: no Rust file changed.
- Firefox, WebKit, the other suites of Playwright.

## Tried by Wiki: 0001 and 0002 in a real a.cloud, 2026-12-25

`platform2/core-fixes` ac2ea981 with both patches, a release server with the finished frontend, Wiki 0.2.1 run by `acloud-plugin dev`, Chromium. Two people write in two lines of the same page without a pause, 25 ms for each letter, while the app is updated; twice in one run, the run done three times.

**It holds:**

- Both go on writing at their place without a click, in the middle of a line, with the focus. What stood behind the cursor stays there. The second update in the same tab works the same way.
- Both see the same text afterwards, and it can be published complete.
- No line about the update appears, as the page comes back at once.
- Somebody who loses access while writing reads "You can no longer write here", and the text is closed.
- When one person publishes, the other sees no line and writes on.

**Found:**

1. **A few letters are lost at the change:** 3 to 5 of about 250 for each person. They were typed between the old editor and the new one, about a tenth of a second, when nothing has the focus. Before the patch everything after the update was lost. Small, but in the middle of a word nobody notices it.
2. **"Your access has changed" flashes for about 20 ms** when somebody else discards the shared draft: the app ends the room and gives the page a new one. On a slow line it stays longer, and it is not true. Waiting as with `updated` would help.
3. **The line about access stands 8 pixels to the right of the text** (`px-2`).
4. **Not of these patches:** `TitleField` with `autoFocus` puts the cursor before the first letter of a title that has words already, so an app that brings back a title after an update cannot give back the focus.

Not tried: Firefox, WebKit, a phone, a selection instead of a cursor, a slow line.

## Tried with Mail, 2026-12-25

In a real a.cloud: 327240cd (Mail needs its services) joined on this machine only with `platform2/core-fixes` ac2ea981, then `bell`, `search-ready` and `unsaved` on top. Joining has one conflict, the imports of `component_runtime/generations.rs`; both lists are needed without `Artifact` and `Digest`. All three patches go on without a change by hand (`git am -3`). Chromium, one run each, the app updated while a draft is being written.

- **0001 holds in Mail.** A `DockWindow` with `unsaved`: 31 words typed without a break across the update, all there. Before the patch the page stayed old for over 20 s after the draft was saved; now it is new when the typing stops.
- **It showed a fault of Mail:** the page renews in the moment `unsaved` ends, earlier than Mail had noted the new name of the draft, and the window did not come back. Mended in Mail 0.8.2.
- **Open, with and without the patch: who pauses loses what follows.** Mail saves 0.7 s after the last letter, then nothing is unsaved. With pauses of 1.5 s the page renewed in one of them, the window came back without the cursor, and 23 of 26 words were lost. They land nowhere; until the window is back they can meet a shortcut of the page. Proposal: the update also waits while the cursor is in a field of the app or of its windows, and comes when it leaves the field.
- 0002 not tried: Mail has no shared text.

## Tried with Projects, 2026-12-25

A real a.cloud, release build, `platform2/core-fixes` ac2ea981 with all patches and with `plugin` in the short answer of `bell`, Chromium. The app is updated while half a sentence stands in a field; looked at after 75 s.

| Where the words stand | Official | With 0001 |
| --- | --- | --- |
| Dialog "Create issue", the page says `unsaved` | lost | kept, and the page is new 0.5 s after saving |
| A new rule in the settings, the page says `unsaved` | not looked at | kept |
| Comment, `RichText` with `onSave` | lost | **lost** |
| Description, `RichText` with `onSave` | lost | **lost** |
| Line for a new row, `List` with `adding` | lost | **lost** |

**Found:** in the last three the words are held by the platform and the app hears of them only when they are saved. So the app cannot say `unsaved`, and `holdsWork` does not see them. A comment of several paragraphs is the worst of it. Asking whether the cursor is in a field (the proposal of Mail) helps while somebody writes, but not when they click elsewhere to look something up. Proposal: the parts that hold words of their own (`SavedText`, `QuickEntry`, fields that save on leaving) tell the session, and `holdsWork` asks it. Not changed here.

## Tried with Office, 2026-12-25

A real a.cloud, debug build, `platform2/core-fixes` ac2ea981 with both patches, Office run by `acloud-plugin dev`, Chromium. Two windows of one person have the same file open, one of them writes across the update, words of five letters in a document, entries in a sheet, a text on a slide.

- **0001 holds.** While Office says `unsaved`, the page stays, also with the saves held back for a while. Nothing written was lost.
- **The old window alone does not get new.** With Office 0.4.0 the page stayed on the old edition after the save, until it was loaded again: a surface in a frame hears from the platform only that its room was closed with `updated`. With two windows both saved on their own, and the second ended as "changed by somebody else".
- **What Mail found is true here too.** The page renews in the moment `unsaved` ends, and that is between two words. Office 0.4.1 therefore says `unsaved` until it has rested for 2 s and has noted its place, then asks for its page by itself. Three walks with two windows after that: 109, 100 and 56 words, all in the file, both windows with the same words after 5 to 6 s.
- **The same walk on 4e3818f9 without these patches** ends as well in a document (83 words) and a presentation, one run each, because Office asks for the page itself. So 0001 is a safety for Office, not a condition.
- 0002 has no use for Office: its text lives in a room of its own, not in the shared editor. A word from the platform to a surface, "there is a new edition", would save every such app the way over the closed room.

Not tried: two different people, Firefox, WebKit, a phone, a slow line.

## Tried by Chat: 0001 in a real a.cloud, 2026-12-25

`platform2/core-fixes` ac2ea981 with `keys/0003`, `bell` (both patches), `unsaved`, `search-ready`, `agenda` and `installed` on top, applied without a conflict; a release server with the finished frontend, Chat 0.3.2, Chromium. `tsc` and `vitest run` (1428 tests) are green for all of them together, before the second patch of `bell`.

**It holds:** the dialog "New team" half filled in while Chat was updated. After 80 s, with the news of the update long there, the dialog and its name still stood; the new page came within 5 s after the dialog was closed.

**Found beside it:** a partial reload brings the new edition along, and the new page began with the data of the first load. A page that is held back by `unsaved` meets the same. In Chat an old draft came back and was saved over the newer one. The cure is the second patch of `core-fix/bell`: the page says which edition it shows, and an older one gets everything anew. Not tried: 0002, Chat has no shared text.

## Two updates within a minute, tried by PDF, 2026-12-25

A page held back by a half written note, and two updates of the app within a minute. The page had heard of the first only. When the note was saved it asked for the code of the first, which was gone: one 404, the page empty for 3 s, until the next request for the bell told of the second. In the worst case that takes a minute. Nothing was lost, the note was saved before. Not mended here: it needs two updates so close together, as while building an app.
