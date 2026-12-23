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
| `src/screens.rs`, `api.rs`, `views.rs` | pages and actions |
| `page/` | the pages; `texts/` in English and German |
| `surface/` | what the plugin draws itself: `photo.ts` crops a photo, `portrait.ts` shows it |

## Work on it

```bash
acloud-plugin dev
```

```bash
cargo run -q --manifest-path ../../../a.cloud/Cargo.toml -p xtask -- verify --rules plugin --root .
acloud-plugin check && acloud-plugin test && acloud-plugin build
```

Tests run against a real PostgreSQL. `SCORECARD.md` compares with Google Contacts, `CORE-REQUESTS.md` lists what the platform lacks.
