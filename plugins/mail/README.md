# Mail

The mail of a person in a.cloud: inbox, conversations, writing, labels, folders, filters, snoozing, search. Messages, folders and sending belong to the mail server of a.cloud; the plugin adds what that server does not know.

## Where things are

| Path | What |
| --- | --- |
| `src/mailbox` | the only place that calls `acloud::mail`; everything else uses its types |
| `src/addressees.rs` | whom to suggest and who is known; the only place that calls the contacts app, whose functions `src/contacts.rs` holds (`acloud-plugin add --optional contacts`) |
| `src/acquaintance.rs` | which new mail the contacts app hears of, each once: whom one wrote to and what known people wrote |
| `src/abroad` | the talk with other mail servers, against traits (`Road`, `Roads`, `Source`); `net` is the internet; waits for a worker without a port (request 20) |
| `src/office/errands.rs`, `src/office/returned.rs` | what waits to leave for other servers, when it is tried again, and the letter that says it did not arrive; shut by `BEYOND` until request 20 is there |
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
- Reading a message is drawn in `page/parts/MessageText.tsx` only.
- Snoozing moves a conversation to the archive and brings it back unread. If nobody opens the plugin when the time comes, a notification says so, and the next visit moves it.
- Filters with one condition become rules of the mail server and work at once. All others run on new mail at the next visit.
- Everything of a person disappears with the person (`src/hooks.rs`).

## Trying it out

`acloud-plugin check`, `acloud-plugin test`, `npm test`, `acloud-plugin dev`. For real mail in `dev`, an administrator adds a domain and addresses, and `acloud mail:serve` runs beside it (`docs/mail-smtp.md` of a.cloud).

Before every push, from this folder:

```bash
cargo run -q --manifest-path ../../../a.cloud/Cargo.toml -p xtask -- verify --rules plugin --root .
```
