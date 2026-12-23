# Mail

The mail of a person in a.cloud: inbox, conversations, writing, labels, folders, filters, snoozing, search. Messages, folders and sending belong to the mail server of a.cloud; the plugin adds what that server does not know.

## Where things are

| Path | What |
| --- | --- |
| `src/mailbox` | the only place that calls `acloud::mail`; everything else uses its types |
| `src/contacts.rs` | the only place that calls the address books |
| `src/doc` | text and HTML of a message to and from the text of the editor |
| `src/search`, `src/index.rs` | what a person types, and the full text index of their messages |
| `src/sorting.rs`, `src/filters.rs` | filters, muted conversations, blocked senders |
| `src/snooze.rs`, `src/jobs.rs` | conversations that come back, cleaning up |
| `src/shown.rs` | attachments that are open on a page; released after two hours |
| `src/screens.rs`, `src/writing.rs`, `src/upkeep.rs` | the routes |
| `page` | the screens; `page/texts` has both languages |
| `surface` | the list of messages, drawn by the plugin itself |

## Rules of the data

- Labels are keywords on the messages (`l-…`), so other mail programs keep them.
- A message without a folder of its own that left the inbox lies in the archive.
- Snoozing moves a conversation to the archive and brings it back unread. If nobody opens the plugin when the time comes, a notification says so, and the next visit moves it.
- Filters with one condition become rules of the mail server and work at once. All others run on new mail at the next visit.
- Everything of a person disappears with the person (`src/hooks.rs`).

## Trying it out

`acloud-plugin check`, `acloud-plugin test`, `npm test`, `acloud-plugin dev`. For real mail in `dev`, an administrator adds a domain and addresses, and `acloud mail:serve` runs beside it (`docs/mail-smtp.md` of a.cloud).
