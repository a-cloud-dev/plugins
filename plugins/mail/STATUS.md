# Status of Mail, 2026-12-24

**Now:** on SDK caa4e90 and a.cloud 5aec211c, all tests green, all eight forms walked by click and by Enter, walked in a real a.cloud in three sizes: mails keep their line breaks and 12,345 unread show as 12K. Mails are drawn by `MailBody`, recipients are chips, `Ctrl+Enter` sends from the text, several messages are written in windows that stay while walking through Mail, undo stands in the toast, counts in the navigation, `#`, `!`, `*` and capitals work everywhere. Senders can be marked important or not for the inbox sorted by it.

**Next:** your review of 01:15 is worked off. Done: 1 (told before, nothing offered or repeated), 2 ("Select all" and "Unread" in the line of the tabs, on a phone only the tabs), 3 (one line of tools; the box of "Select all" is gone, it is a button), 5. Need elements, asked for in request 16: the one search field, text that fills the window, fields without labels, the round button on a phone. Next I walk what you did not: attachments, snoozing, filters, two people, 50,000 mails.

**Waits for** (`CORE-REQUESTS.md`): elements from your review (16), keys inside a window and Tab into the text (1), `unsaved` for a page, so that an answer typed and left within a second is not lost (14), full height of the list needs a margin above a filled surface (12), full text search under 100 ms (7), paper clip, scrolling (12).

**Questions:** none. The answers of 18:40 are taken: letters stay with the list and the conversation. For you to know: pnpm 12 refuses `server/pnpm-lock.yaml` because lucide-react 1.96.0, magic-string 1.5.3, minimatch 11.0.22 and @isaacs/nonrecursive-glob-match 1.1.10 were less than a day old; I build with your pinned 10.6.3, which does not check that.
