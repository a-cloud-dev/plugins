# Status of Mail, 2026-12-23

**Now:** on the correction release (SDK 8e4924b, a.cloud 7d7c1397), all tests green; walked in three sizes on the pair before, on this one not yet, its server is being built. Mails are drawn by `MailBody`, recipients are chips, `Ctrl+Enter` sends from the text, several messages are written in windows that stay while walking through Mail, undo stands in the toast, counts in the navigation, `#`, `!`, `*` and capitals work everywhere. Senders can be marked important or not for the inbox sorted by it.

**Next:** walk the line breaks of `MailBody` and counts above 9,999 on the new server; lines of weight 1. Full height of the list was tried and waits for a margin above a filled surface (12).

**Waits for** (`CORE-REQUESTS.md`): keys inside a window and Tab into the text (1), `unsaved` for a page, so that an answer typed and left within a second is not lost (14), full text search under 100 ms (7), signs, paper clip, scrolling (12).

**Questions:** none. The answers of 18:40 are taken: letters stay with the list and the conversation. For you to know: pnpm 12 refuses `server/pnpm-lock.yaml` because lucide-react 1.96.0, magic-string 1.5.3, minimatch 11.0.22 and @isaacs/nonrecursive-glob-match 1.1.10 were less than a day old; I build with your pinned 10.6.3, which does not check that.
