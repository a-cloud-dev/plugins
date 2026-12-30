# Contacts

People, phone numbers and addresses, in the address books that phones and computers sync with.

## Where the data is

In tables of this app, nowhere else. `card` holds each contact once: the vCard as it was written, beside it what lists and search need from it. `card_key` holds its addresses and numbers, `tally` the counts shown in the navigation. Every write goes through `src/shelf/` and does all of it in one transaction: card, keys, counts, history, and the counter of its address book that phones ask for.

`scope` says who sees a card: the number of its book is everyone who reads the book, the same number with a minus is only its owner (private cards), 0 is a group of a phone, which is no person.

Phones and computers reach the same cards through CardDAV: `plugin.toml` names the paths, `src/door.rs` takes the request, `src/dav/` answers it. They sign in with an app password.

What the plugin does not know in a vCard stays in it: `src/vcard/` changes single lines and leaves the others as they were.

Every change is noted with the contact as it was before (`change`), for 30 days. History, undo and bin are made of it, also for what a phone changed.

Every page with contacts watches its address books. A change, a share and its end tell them (`shelf::subject`), and open pages load again. A form does not watch: it compares when it is saved.

## Parts

| Path | What is in it |
| --- | --- |
| `src/list.rs`, `record.rs`, `tally.rs` | the list, what is read from a vCard, counts |
| `src/change.rs`, `journal.rs`, `history.rs`, `events.rs`, `deeds.rs` | change, note, undo, bin, history |
| `src/vcard/` | read, change and write vCards |
| `src/merge.rs`, `union.rs` | find duplicates, unite them |
| `src/paper.rs`, `surface/paper.ts` | the contacts for the printer, 100 at a time |
| `src/exchange/` | import and export: vCard, Google CSV, Outlook CSV |
| `src/sharing.rs`, `labels.rs`, `birthdays.rs`, `photos.rs` | address books and rights, labels, agenda, pictures |
| `src/dav/` | CardDAV: a request of a phone in, an answer out; knows no server. `large.rs` keeps an answer that is too large for one piece for an hour |
| `src/door.rs` | the way from the server to `src/dav/`, with the account of the person |
| `src/shelf/` | address books, their cards, shares and the counter of changes; nothing else touches these tables |
| `src/reached.rs` | whom a person wrote to, numbers found under mails, as told by a mail app |
| `src/lookup.rs`, `api.rs` | what other apps may ask |
| `src/screens.rs`, `views.rs` | pages and actions |
| `page/` | the pages; `texts/` in English and German |
| `surface/` | what the plugin draws itself: `photo.ts` crops a photo, `portrait.ts` shows it |

## For other apps

`acloud-plugin add --optional contacts` gives an app these functions, always with the rights of the person who asks, from own and shared address books:

| Function | Given | Answer |
| --- | --- | --- |
| `find` | words, how many (at most 50) | name and mail address, one line for each address, best first: the name begins so, a word of it begins so, the address, anything else of the contact; among equals those written to most (`wrote`). People one wrote to and has not saved are found too. Without words: whom the person writes to most, for a field that has just been entered. The same address stands once |
| `known` | up to 50 addresses | those of them that stand in a book, written as they were given |
| `wrote` | up to 500 people: name (may be empty) and address | nothing. Call it once for each mail that is sent, with everybody in To, Cc and Bcc but the sender. It feeds "Frequently contacted" and "Other contacts" |
| `heard` | the address a mail came from, its text without HTML | nothing. Call it when somebody opens a mail. Telephone numbers in the last lines are offered on the page of the contact; nothing else of the text is kept, and nothing at all when the address stands in no book |
| `birthdays` | from, to as `2026-12-24`, up to 800 days | contact, book, uid, name, date, age. At most the first page, up to 480 KiB: some 3,500 birthdays |
| `birthdays_from` | the same, and `next`: nothing for the first page, then what the page before gave | the birthdays of this page by day, and `next` as long as there are more. A person with several birthdays in the range stands on one page |

- Upper and lower case do not matter, in `find` accents neither: `jorg` finds Jörg. In `known` they do: `moller@…` is not `möller@…`.
- `wrote` and `heard` write, so they cannot be called from a route that may only read. They take 8 and 20 ms.
- Contacts calls no other app, so every app may call it: the platform refuses apps that call each other in a circle.
- `find` is made to be asked while typing: 28 to 44 ms with 10,000 contacts and 2,000 people written to. `known` takes about 10 ms, ask for all addresses at once.
- What a phone or computer changed is there with the next call.
- An address in a book says that the person wrote it down, not that a mail really came from there.

What it cannot do: [`docs/limits.md`](docs/limits.md).

## What is shipped, and where it is from

- `assets/icon.svg` was drawn for this app, no template.
- `assets/*.webp` are pictures of this app, taken in a test a.cloud. The people, addresses and companies in them are invented.
- `src/exchange/names.rs` holds the names of columns that Google Contacts, Outlook and Thunderbird write into their tables, collected by hand so that they can be read. No text, file or picture of these products is shipped.
- No word lists, fonts, sounds or pictures of anybody else. Icons and letters of the pages come from a.cloud.

## Work on it

```bash
acloud-plugin dev
```

```bash
acloud-plugin check && acloud-plugin test && acloud-plugin build
```

Before every push, `./build.sh test contacts` at the root of this repository. Tests run against a real PostgreSQL.
