# Contacts

People, phone numbers and addresses, in the address books that phones and computers sync with.

## Where the data is

The address books of a.cloud are the truth: a contact is a vCard there, and CardDAV clients read and write the same one. The plugin keeps a copy of what lists and search need in its own tables (`card`, `card_key`, `card_text`, `tally`) and brings it up to date before each page with the changes since the last time (`src/mirror.rs`). A change is always written to the address book first (`src/change.rs`), then read back.

What the plugin does not know in a vCard stays in it: `src/vcard/` changes single lines and leaves the others as they were.

Every change is noted with the contact as it was before (`change`), for 30 days. History, undo and bin are made of it, also for what a phone changed.

## Parts

| Path | What is in it |
| --- | --- |
| `src/mirror.rs`, `store.rs`, `record.rs`, `tally.rs` | bring the copy up to date, count |
| `src/change.rs`, `history.rs`, `deeds.rs` | change, undo, history |
| `src/vcard/` | read, change and write vCards |
| `src/merge.rs`, `union.rs` | find duplicates, unite them |
| `src/exchange/` | import and export: vCard, Google CSV, Outlook CSV |
| `src/sharing.rs`, `labels.rs`, `birthdays.rs`, `photos.rs` | address books and rights, labels, agenda, pictures |
| `src/dav/` | CardDAV: a request of a phone in, an answer out; knows no server |
| `src/shelf/` | address books, their cards, shares and the counter of changes; nothing else touches these tables |
| `src/lookup.rs`, `api.rs` | what other apps may ask |
| `src/screens.rs`, `views.rs` | pages and actions |
| `page/` | the pages; `texts/` in English and German |
| `surface/` | what the plugin draws itself: `photo.ts` crops a photo, `portrait.ts` shows it |

## For other apps

`acloud-plugin add --optional contacts` gives an app these functions, always with the rights of the person who asks, from own and shared address books:

| Function | Given | Answer |
| --- | --- | --- |
| `find` | words, how many (at most 50) | name and mail address, one line for each address, best first: the name begins so, a word of it begins so, the address, anything else of the contact. The same address stands once |
| `known` | up to 50 addresses | those of them that stand in a book, written as they were given |
| `birthdays` | from, to as `2026-12-24`, up to 800 days | contact, book, uid, name, date, age |

- Upper and lower case do not matter, in `find` accents neither: `jorg` finds Jörg. In `known` they do: `moller@…` is not `möller@…`.
- `find` is made to be asked while typing: 13 to 33 ms with 10,000 contacts. `known` takes about 10 ms, ask for all addresses at once.
- What a phone or computer changed is there with the next call. Somebody who never opened Contacts and has thousands of cards gets them in portions of 500 with the first calls.
- An address in a book says that the person wrote it down, not that a mail really came from there.

## Work on it

```bash
acloud-plugin dev
```

```bash
cargo run -q --manifest-path ../../../a.cloud/Cargo.toml -p xtask -- verify --rules plugin --root .
acloud-plugin check && acloud-plugin test && acloud-plugin build
```

Tests run against a real PostgreSQL. `SCORECARD.md` compares with Google Contacts, `CORE-REQUESTS.md` lists what the platform lacks.
