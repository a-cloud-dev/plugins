# Mail

The mail of a person in a.cloud: inbox, conversations, writing, labels, folders, filters, snoozing, search. It is its own mail server: it takes mail in, delivers it to others, answers mail programs and keeps everything in its own tables.

## Where things are

| Path | What |
| --- | --- |
| `src/gate.rs`, `src/smtp`, `src/imap`, `src/wire` | the ports 25, 587, 465, 143 and 993: what other servers and mail programs say, and the answers |
| `src/office` | what happens to mail that comes in or is handed in: to whom it goes, forwarding, the absence reply; `copies` keeps what a program sends under Sent |
| `src/store` | the only place with the tables of letters, folders and addresses |
| `src/mime` | takes a letter apart, also a broken one; `charset` finds out how it is written |
| `src/drawn` | what of a letter is drawn, within bounds |
| `src/mailbox` | what the app sees of the store: its types and its rights |
| `src/addressees.rs` | whom to suggest and who is known; the only place that calls the contacts app, whose functions `src/contacts.rs` holds (`acloud-plugin add --optional contacts`) |
| `src/acquaintance.rs` | which new mail the contacts app hears of, each once: whom one wrote to and what known people wrote |
| `src/abroad` | the talk with other mail servers, against traits (`Road`, `Roads`, `Source`); `net` is the internet |
| `src/office/errands.rs`, `src/office/returned.rs` | what waits to leave for other servers, when it is tried again, and the letter that says it did not arrive |
| `src/invitation.rs` | finds the calendar file of a mail and asks the calendar app about it, whose functions `src/calendar.rs` holds (`acloud-plugin add --optional calendar`) |
| `src/doc` | text and HTML of a message to and from the text of the editor |
| `src/search`, `src/index.rs` | what a person types, and the full text index of their messages |
| `src/sorting.rs`, `src/filters.rs` | filters, muted conversations, blocked senders |
| `src/category` | the tabs of the inbox: rules, and what a person corrected |
| `src/peek.rs` | the look inside a text attachment |
| `src/subscriptions.rs` | senders with a link to unsubscribe |
| `src/spam.rs` | what a person marked as spam or not, and what follows from it |
| `src/proof/` | who a mail really is from: `spf`, `dkim`, `dmarc`; `witness` hashes a message while it streams in, `internet` asks the name server |
| `src/bin.rs` | trash and spam older than 30 days |
| `src/import/` | files with mail of other programs: `cut` takes a box apart, `hints` reads labels and marks, `carry` is the job, which goes on where it stopped |
| `surface/bring/` | the browser cuts a file where a message begins and sends the next part when the last one is stored; a `FileField` takes 64 MB at most, mail of ten years has gigabytes |
| `src/snooze.rs`, `src/jobs.rs` | conversations that come back, cleaning up |
| `src/shown.rs` | attachments that are open on a page; released after two hours |
| `src/screens.rs`, `src/writing.rs`, `src/upkeep.rs` | the routes |
| `page` | the screens; `page/texts` has both languages |
| `surface` | the list of messages, drawn by the plugin itself |

## Rules of the data

- Labels are keywords on the messages, so other mail programs keep them.
- A message without a folder of its own that left the inbox lies in the archive.
- The tab of a message is the keyword `$cat-…`. Mail without one is in the first tab, so nothing can get lost by a rule.
- Reading a message is drawn in `page/parts/Content.tsx` only.
- Snoozing moves a conversation to the archive. A job brings it back unread at its time, and a notification says so.
- Filters run when a mail arrives, whether anybody has the app open or not.
- Everything of a person disappears with the person (`src/hooks.rs`).

## Trying it out

`acloud-plugin check`, `acloud-plugin test`, `npm test`, `acloud-plugin dev`. For real mail in `dev`, enter a domain in the settings of the app; everybody then has an address on it.

Before every push, from this folder:

```bash
cargo run -q --manifest-path ../../../a.cloud/Cargo.toml -p xtask -- verify --rules plugin --root .
```

## Settings of the administrator

Ready for `plugin.toml` as soon as Mail is on a pair that knows `[settings]`; checked with the tool of 0.93.1 and looked at in its administration in both languages and on a phone; refused by the one Mail is on now.

```toml
[settings.domains]
name = { en = "Mail domains", de = "Mail-Domains" }
hint = { en = "The part of your addresses after the @. Everybody gets an address on the first one. Several are separated by commas.", de = "Der Teil eurer Adressen nach dem @. Alle bekommen eine Adresse mit der ersten. Mehrere werden durch Kommas getrennt." }
example = { en = "example.org" }
required = true

[settings.server]
name = { en = "Name of the mail server", de = "Name des Mailservers" }
hint = { en = "Other servers and mail programs reach Mail under this name. Left empty, Mail takes your first domain with \"mail\" before it.", de = "Unter diesem Namen erreichen andere Server und Mailprogramme die App. Bleibt das Feld leer, nimmt Mail eure erste Domain mit „mail“ davor." }
example = { en = "mail.example.org" }
```

## Where what Mail ships comes from

Everything that is data and not code was made for this app and stands under the licence of this repository. Nothing was taken from Gmail or another mail program.

| What | Where | Source |
| --- | --- | --- |
| Icon of the app | `assets/icon.svg` | drawn for Mail |
| Pictures for the App Store | `assets/*.png` | screenshots of Mail with invented people and mails |
| Signs in the list and the mail | `surface/list/icons.ts` | drawn for Mail |
| Words that sort mail into tabs, names of networks and of mail groups | `src/category/rules.rs` | written for Mail, no list from elsewhere |
| Words that show the way out of a list | `src/subscriptions.rs` | written for Mail |
| Texts in English and German | `page/texts`, `src/language.rs` | written for Mail |

No font, sound, dictionary, template or list of spam words is shipped. What is learnt about spam stays in the database of the server. The pictures in `pictures/` and the signed mails in `src/proof/samples/` are for tests and reviews and are not in the package.

The crates are all under licences that allow this use (MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, Zlib, 0BSD, BSL-1.0, Unicode-3.0, Unlicense). One comes from a repository and not from crates.io: `mailcraft-html` (github.com/UCSLabs/mailcraft, MIT OR Apache-2.0). Its licence texts lie in the root of that repository, not beside the crate.
