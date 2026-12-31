# Chat

Chat, teams with channels, meetings and calls in one app for a.cloud.

- `src/messenger/` keeps rooms, members, messages, reactions and read marks in tables of its own. Every change takes the next number of its room, in the order of commits, so whoever goes on from a number misses nothing. The rest of `src/` reaches them only through its functions and keeps teams, sections, calls, meetings, saved messages and statuses itself. The calendar is reached only through `src/datebook.rs`.
- `page/` draws the areas with the elements of the cloud.
- `surface/` draws the list of chats and the conversation in a sealed frame.
- `tests/suite/` runs the server parts against a real PostgreSQL, `page/*.test.ts` the parts of the pages.

## Build

`./build.sh chat` at the root of this repository builds the app, `./build.sh test chat` tests it. By hand, after one of the two has fetched the SDK:

```bash
npm install --no-package-lock
```

```bash
acloud-plugin check && acloud-plugin build
```

## Test

```bash
acloud-plugin test
```

```bash
npx vitest run page && npx tsc --noEmit -p page && npx tsc --noEmit -p surface
```
- `surface/sealed/` is for encrypted chats, see [docs/matrix.md](docs/matrix.md): keys, messages, files, the recovery key and the index of words, all kept on the device with `surface.store`. The conversation in `surface/talk/` uses it. The server offers encrypted chats only when the package holds the files of `sealed/build.sh` and the setting `sealed_chats` is on.
- `sealed/` is a crate of its own for the browser: `matrix-sdk-crypto` with a store of ours for the keys. `cargo test` in that folder.
  - **Before the tests: `sealed/build.sh`.** It writes `surface/assets/keys/`, which git does not hold, and the sums of sources and files into `sealed/built.sha256`, which git does hold. The same sources must give the same files, else it stops. Releases run it with `--check`: it records nothing, stops when their platform has no lines yet, and prints the lines it would need. `./build.sh test chat` tests everything first and then stops with those lines. The one tool from outside, `wasm-bindgen-cli`, is built from the crate whose sum stands in `sealed/tool.sha256`. When the sources change, all lines go: commit those of your computer, let the checks run, and add the lines they print for `x86_64-unknown-linux-gnu`. A test of the plugin fails when the files are older than their sources. Without the files `acloud-plugin` stops at `[settings.sealed_chats]`: run `sealed/build.sh`.
  - `Shelf` is the store on the device: names, read, and one change that is kept whole or not at all.
  - The library itself saves a new channel and the room key in it in two writes. A tab that closes in between loses the key. So `Engine::step` gathers all that one step changes and writes it at once. **What a step gives back may only be sent after the step is done.**
  - `policy` says who gets keys (only devices their own person signed) and how far a message can be trusted. What comes back from a backup counts as `Restored`: the server knows the public key of the backup, so it cannot prove who wrote.
  - `recovery` makes the recovery key and opens everything with it on a new device, in the way Matrix describes it, so other programs should open it too (not tried yet).
  - `Desk` is all of it for a page: Matrix JSON in, Matrix JSON out. `letters`, `prepares`, `signs` give requests, `told` takes the answer, and only then comes the next. An error is one word (`wrongKey`, `noKey`, `overtaken`, …), never a text, so nothing readable can slip out with it. `browser` is the thin cover for Wasm.
  - The tests walk through a talk of two devices and break it at every single write, before and right after it.
- `src/matrix/` answers programs that speak Matrix. It is plain code: a question as bytes, an answer as bytes, and `House` in between, which says what it needs to know. It knows no server and no table.
- `src/programs/` is that `House` with our tables behind it. Programs write through the same functions as our pages, so names, threads, notices and rights are the same. What is refused leaves nothing behind. It only waits for a path to be served at.

## Recording a dialogue with a real program

`tests/matrix/dialogues/` keeps what real programs asked and what they were told; the tests ask the same again. To record anew, run the program outside of this folder with its own packages:

```bash
DIALOGUE=nio.json PROGRAM="matrix-nio 0.25.2" cargo test --test matrix record -- --ignored
```

```bash
python tests/matrix/programs/python.py --finish
```

`web.mjs` does the same for `js-sdk.json` with matrix-js-sdk 45.4.0, started in a folder that has it. Both programs check for themselves that they understood every answer.

`sealed.mjs` walks through rooms with encryption: signatures, a backup of the keys, a second device that reads the old messages again. It needs our real tables.

`short.mjs` walks through the short sync of new programs (`org.matrix.simplified_msc3575`): a list of rooms, opening one, typing, receipts, an encrypted room. It needs our real tables, too.

`ours.mjs` lets our own keys (`sealed/`) talk to matrix-js-sdk in an encrypted room, starts them anew in between, loses a device and comes back with the recovery key. At the end no request may hold a readable word. It needs our real tables and our keys built for Node:

```bash
sealed/target/wasm-bindgen-cli-0.2.131/bin/wasm-bindgen --target nodejs --out-dir /tmp/sealed sealed/target/wasm32-unknown-unknown/release/chat_sealed.wasm
```

Then start the program with `SEALED=/tmp/sealed/chat_sealed.js`.

`surface.mjs` does it in the browser: two people, each in the surface of Chat in a running a.cloud, with the keys the package carries. Start it with `CLOUD` (its address) and `PASSWORD` (of `admin`), in a folder that has Playwright.

To let the same programs talk to our real tables, start `cargo test --test suite programs::serve -- --ignored` in place of the recorder.

## Where the things we ship come from

Everything here was made for Chat and stands under the licence of this repository (AGPL-3.0). Nothing was copied from another collection.

| What | Where | Source |
| --- | --- | --- |
| Icon of the app | `assets/icon.svg` | drawn for Chat |
| Signs in the conversation | `surface/talk/icons.tsx` | drawn for Chat, as paths in the code |
| List of emoji and their short names | `page/shared/emoji.ts` | written for Chat. It holds only characters of Unicode and words; the pictures are those of the person's own system, none is shipped |
| Sound of a call | `surface/talk/useTone.ts` | made in the browser by an oscillator, no recording |
| Pictures of the store | `assets/*.webp` | taken from the running app, people and words are invented |

Fonts and the signs of the pages come from a.cloud. Libraries: React and `@a-cloud/ui` in the page, the crates of `Cargo.lock` in the server part.

The keys for encrypted chats (`surface/assets/keys/`) are built from the crates of `sealed/Cargo.lock`, unchanged from crates.io. Most stand under MIT or Apache-2.0, among them `matrix-sdk-crypto` and `vodozemac` (Apache-2.0). Others: `as_variant`, `eyeball`, `eyeball-im` and `readlock` (MPL-2.0), `imbl` and `imbl-sized-chunks` (MPL-2.0 or later), the `dalek` crates and `subtle` (BSD-3-Clause), `const_panic`, `konst` and `typewit` (Zlib), the `icu` crates and their helpers (Unicode-3.0). To see them all: `cargo tree --target wasm32-unknown-unknown -e normal --format '{p} {l}'` in `sealed/`.
