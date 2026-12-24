# Chat

Chat, teams with channels, meetings and calls in one app for a.cloud. What it can do, measured against Microsoft Teams, is in [SCORECARD.md](SCORECARD.md); what it misses from the platform in [CORE-REQUESTS.md](CORE-REQUESTS.md).

- `src/messenger/` keeps rooms, members, messages, reactions and read marks in tables of its own. Every change takes the next number of one counter, in the order of commits, so whoever goes on from a number misses nothing. The rest of `src/` reaches them only through its functions and keeps teams, sections, calls, meetings, saved messages and statuses itself. The calendar is reached only through `src/datebook.rs`.
- `page/` draws the areas with the elements of the cloud.
- `surface/` draws the list of chats and the conversation in a sealed frame.
- `tests/suite/` runs the server parts against a real PostgreSQL, `page/*.test.ts` the parts of the pages.

## Build

The SDK lies beside this repository.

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
