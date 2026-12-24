# Mail, Chat and Contacts leave the core

The owner wants this before any other polish: no line about mail, chat, calls, calendars or contacts in a.cloud. **Each app takes its part over itself, now, on its own machine.** Nobody waits for another. No transition: nobody has a.cloud installed. The score card rests until your part stands.

The code of today is in `a-cloud-dev/a.cloud` on `main`. It is ours: take what is good, leave what is not, no second copy of a thing. The rules of the plugins repo hold for what you take.

## The way, the same for all

1. One module holds every access to the storage of the core (Calendar: `src/provider`, Contacts: `src/shelf.rs`). Its tests say what it does for a person.
2. Own tables behind that module. Lists name only the columns they show. A change counter given in the order of commits, so that a phone never misses a change; a test with two writers and a reader in between.
3. The protocol, as plain code that knows no server: bytes in, bytes out, tested without a network, with recorded dialogues of real programs.
4. The protocol connected to the platform: `#[acloud::serve]` for paths, `#[acloud::service]` with `#[port]` for connections.
5. Tell the lead in `STATUS.md`, first line, "leaves the core: step N stands". With step 4 answering for the first time, the lead deletes the core code.

Steps 1 to 3 need nothing new: **start now on the pair you have.** Commit and push small, at least every hour.

## Contacts

- Take over: address books, cards, groups, shares, CardDAV. Core: `crates/core/src/{collections*,contacts*}`, `crates/dav`, tests `crates/dav/tests/dav/carddav*`.
- Paths: `/.well-known/carddav`, `/remote.php/dav/addressbooks/users/{user}/`, `{book}/`, `{book}/{card}.vcf`, with PROPFIND, PROPPATCH, MKCOL, GET, HEAD, PUT with `If-Match` and `If-None-Match`, DELETE, and the reports addressbook-query, addressbook-multiget, sync-collection. The storage of Calendar is built the same way on the branch `lead/calendar-storage`: read it, take its shape.
- `#[acloud::serve]` comes with the pair of today. 50,000 cards, a list in under 10 ms.

## Mail

- Take over: domains, mailboxes, messages, rules, vacation, the outbox with its retries, DKIM, receiving, submission, IMAP. Core: `crates/mail` and `crates/core/src/mail`.
- Order: receive one mail, store it, show it in the app, hand it to a mail program over IMAP. Then sending with DKIM and retries, then the rest. The first way decides when the core code goes.
- Ports 25, 465, 587, 143, 993. Read `guide/service.md` on the branch `sdk/services` and `docs/platform-2/service-interface.md` on `platform2/services` (a.cloud): it says how a connection, a sign-in, a step and its limits look. Write step 3 against a small trait of your own for a connection, so that step 4 is a few lines. A pair to build against comes as soon as it is joined with the release of today.
- The attachments of a message are blobs, not rows. A mail from outside is hostile: sizes, depth of parts, header count, no trust in names of files, a limit for every connection that is not signed in.

## Chat

- Take over: rooms, members, messages, reactions, read marks, search, files, meetings, and the setting up of calls. Core: `crates/core/src/{chat*,rooms*,calls*}`, `crates/matrix`.
- Order: rooms and messages in tables of your own with live delivery through the live channel of the SDK, then calls between two and in groups, then the paths for Matrix programs with `#[acloud::serve]`.
- The media of calls stay with the media server; the app decides who may enter and gives the entry. Say in `CORE-REQUESTS.md` what is missing for it, in general words another app could use, too.
- A message is seen by the others in under 100 ms, a room with 100,000 messages opens in under 100 ms.

## What the core keeps

People, sign-in, rights, files, sending a general mail, notices, live channel, paths and ports as such. If you believe a piece belongs there: only when a second, different app would use it. Write it down, go on with the next thing.
