# Status of Mail, 2026-12-23

**Now:** on SDK caa4e90 and a.cloud 5aec211c, all tests green, all eight forms walked by click and by Enter, walked in a real a.cloud in three sizes: mails keep their line breaks and 12,345 unread show as 12K. Mails are drawn by `MailBody`, recipients are chips, `Ctrl+Enter` sends from the text, several messages are written in windows that stay while walking through Mail, undo stands in the toast, counts in the navigation, `#`, `!`, `*` and capitals work everywhere. Senders can be marked important or not for the inbox sorted by it.

**Next:** ready for your walk. Everything daily or weekly that is still worse than Gmail waits for the core (below); what I can build goes on with lines of weight 1. New with this pair: a message being written stays open in every other app and leads back to where one was, signs for mail, `useNarrow()`; from a walk with the eyes of Gmail: searched words are set off in the results, which are narrowed with a press. Since your last review: drafts with half a recipient, with a hidden copy only, or open in two windows are never lost.

**Waits for** (`CORE-REQUESTS.md`): keys inside a window and Tab into the text (1), `unsaved` for a page, so that an answer typed and left within a second is not lost (14), full height of the list needs a margin above a filled surface (12), full text search under 100 ms (7), paper clip, scrolling (12).

**Questions:** none. The answers of 18:40 are taken: letters stay with the list and the conversation. For you to know: pnpm 12 refuses `server/pnpm-lock.yaml` because lucide-react 1.96.0, magic-string 1.5.3, minimatch 11.0.22 and @isaacs/nonrecursive-glob-match 1.1.10 were less than a day old; I build with your pinned 10.6.3, which does not check that.
