# Chat

Chat, teams with channels, meetings and calls in one app for a.cloud. What it can do, measured against Microsoft Teams, is in [SCORECARD.md](SCORECARD.md); what it misses from the platform in [CORE-REQUESTS.md](CORE-REQUESTS.md).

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
