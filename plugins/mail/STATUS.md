# Status of Mail, 2026-12-24

**leaves the core: step 4 stands: 25, 587, 465, 143 and 993 answer from the app.** Walked with real mail clients on your server: in with and without STARTTLS, 20 MB there and back byte for byte, handed in from a phone, IDLE. The mail part of the core can go, but for sending outside (20). **Stops an installation: the server refuses every app with a badge (26).** `acloud::mail` is called nowhere. Lists, folders, drafts, sending with undo and at a time, rules, absence, search and the drawing of a mail are mine; walked in the browser: Ada writes, Ben reads. The pair is yours of 11:45, a.cloud 8a917b54 / SDK 6d043f3. **Counter:** one per person, taken before every write; fifty people get mail at once while a further mailbox is held open, nobody waits (`src/store/tests.rs`).

**Now:** speed with 50,000 mails in the app and over IMAP. **Set the domain** in the settings of the app (`domains`, example `example.org`); everybody gets an address of their name at the first visit.

**Honest gaps:** mail to other servers is kept under "Sent" and named as not delivered, because a plugin cannot open a connection to port 25 yet (request 20). Pictures from the web are counted, not shown (request 21).

**To know:** `mail-parser` 1.0 needs Rust 1.98, so `plugins/mail/rust-toolchain.toml` names 1.99, the compiler of your release workflow.

**New:** an invitation stands on top of its mail with Yes, Maybe, No, read and answered by Calendar 866896fa (`src/invitation.rs`, `page/parts/Invited.tsx`); walked on one server with the three usual shapes, a whole day, a series, a foreign sender, a mail not meant for the reader and a cancellation; it names one's dates at the same time (`between`). The answer stands in the calendar; that it arrives at a stranger's Gmail or Outlook is not tried. People come from Contacts (`find`, `known`, `src/addressees.rs`).

**To know before you try it:** until request 30 of Chat is mended, a missing optional app ends the request with 403. Without Calendar only the invitation says that the calendar app does not answer; without Contacts the suggestions fail, and new mail would do the same to the inbox. Install Contacts and Calendar first, then Mail.

**Waits for** (`CORE-REQUESTS.md`): a way out to port 25 and the name server (20), **a missing optional app must not end the request (30 of Chat)**, most urgent: a starred mail one has answered is gone from "Starred", labels alike; the mended query is in request 17, `/` out of the list into the search, text that fills the window and tools at its foot (16), keys inside a window and Tab into the text (1), `unsaved` for a page, so that an answer typed and left within a second is not lost (14), full height of the list needs a margin above a filled surface (12), full text search under 100 ms (7), paper clip, scrolling (12).

**Questions:** none, thank you for the answers of 11:00. Your rules of 09:00 are looked through. The answers of 18:40 are taken: letters stay with the list and the conversation. For you to know: pnpm 12 refuses `server/pnpm-lock.yaml` because lucide-react 1.96.0, magic-string 1.5.3, minimatch 11.0.22 and @isaacs/nonrecursive-glob-match 1.1.10 were less than a day old; I build with your pinned 10.6.3, which does not check that.
