# Status of Mail, 2026-12-24

**Now:** on SDK ee75d9e and a.cloud 73fdd82f, all tests green, all eight forms walked by click and by Enter, walked in a real a.cloud in three sizes: mails keep their line breaks and 12,345 unread show as 12K. Mails are drawn by `MailBody`, recipients are chips, `Ctrl+Enter` sends from the text, several messages are written in windows that stay while walking through Mail, undo stands in the toast, counts in the navigation, `#`, `!`, `*` and capitals work everywhere. The inbox sorted by importance follows marks and now also learns whose mail is nearly always read.

**Taken today:** the one search field in the bar, with people suggested while typing; Mail's own is gone. "To" and "Subject" are lines, the round button writes on a phone. Pictures: `pictures/list-1440-light.png`, `list-375-light.png`, `search-1440-light.png`, `conversation-375-light.png`.

**New:** an invitation stands on top of its mail with Yes, Maybe, No, read and answered by Calendar 866896fa (`src/invitation.rs`, `page/parts/Invited.tsx`); walked on one server with the three usual shapes, a whole day, a series, a foreign sender, a mail not meant for the reader and a cancellation; it names one's dates at the same time (`between`). The answer stands in the calendar; that it arrives at a stranger's Gmail or Outlook is not tried. People come from Contacts (`find`, `known`, `src/addressees.rs`).

**To know before you try it:** until request 30 of Chat is mended, a missing optional app ends the request with 403. Without Calendar only the invitation says that the calendar app does not answer; without Contacts the suggestions fail, and new mail would do the same to the inbox. Install Contacts and Calendar first, then Mail.

**Next:** walking on. The review of 01:15 is worked off as far as the elements go.

**Waits for** (`CORE-REQUESTS.md`): **a missing optional app must not end the request (30 of Chat)**, most urgent: a starred mail one has answered is gone from "Starred", labels alike; the mended query is in request 17, `/` out of the list into the search, text that fills the window and tools at its foot (16), keys inside a window and Tab into the text (1), `unsaved` for a page, so that an answer typed and left within a second is not lost (14), full height of the list needs a margin above a filled surface (12), full text search under 100 ms (7), paper clip, scrolling (12).

**Questions:** none, thank you for the answers of 11:00. Your rules of 09:00 are looked through. The answers of 18:40 are taken: letters stay with the list and the conversation. For you to know: pnpm 12 refuses `server/pnpm-lock.yaml` because lucide-react 1.96.0, magic-string 1.5.3, minimatch 11.0.22 and @isaacs/nonrecursive-glob-match 1.1.10 were less than a day old; I build with your pinned 10.6.3, which does not check that.
