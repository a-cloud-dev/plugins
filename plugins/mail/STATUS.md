# Status of Mail, 2026-12-24

**Now:** on SDK ee75d9e and a.cloud 73fdd82f, all tests green, all eight forms walked by click and by Enter, walked in a real a.cloud in three sizes: mails keep their line breaks and 12,345 unread show as 12K. Mails are drawn by `MailBody`, recipients are chips, `Ctrl+Enter` sends from the text, several messages are written in windows that stay while walking through Mail, undo stands in the toast, counts in the navigation, `#`, `!`, `*` and capitals work everywhere. The inbox sorted by importance follows marks and now also learns whose mail is nearly always read.

**Taken today:** the one search field in the bar, with people suggested while typing; Mail's own is gone. "To" and "Subject" are lines, the round button writes on a phone. Pictures: `pictures/list-1440-light.png`, `list-375-light.png`, `search-1440-light.png`, `conversation-375-light.png`.

**New:** while typing the search offers mails by subject and one's own earlier searches (table `searched`, migration 0009, can be forgotten).

A right click on a row opens its menu, as in Gmail (the kit has no menu at the pointer, so the list draws it; `pictures/menu-1440-light.png`). Mended with it: beside an open conversation, snoozing another row by its button snoozed the open one.

On a phone holding a row chooses it, and a tap then chooses the others (it opened the mail before).

**Next:** go on walking. Your review of 01:15 is worked off as far as the elements go; attachments up to 3.3 MB, snoozing, filters, two people and 50,000 mails are walked and measured (`SCORECARD.md`), five faults found on the way are mended.

**Waits for** (`CORE-REQUESTS.md`): **most urgent: a starred mail one has answered is gone from "Starred", labels alike; the mended query is in request 17**, `/` out of the list into the search, text that fills the window and tools at its foot (16), keys inside a window and Tab into the text (1), `unsaved` for a page, so that an answer typed and left within a second is not lost (14), full height of the list needs a margin above a filled surface (12), full text search under 100 ms (7), paper clip, scrolling (12).

**Questions:** none. Your three rules of 09:00 are looked through: no `AppHeader` of Mail's own any more (taken out before your correction of 09:10 and left so: `Page` draws the title, nothing of our own in its place), `ANY` for the one list behind a query, no `autoFocus` in the six dialogs, each opens in its first field and gives the focus back. The answers of 18:40 are taken: letters stay with the list and the conversation. For you to know: pnpm 12 refuses `server/pnpm-lock.yaml` because lucide-react 1.96.0, magic-string 1.5.3, minimatch 11.0.22 and @isaacs/nonrecursive-glob-match 1.1.10 were less than a day old; I build with your pinned 10.6.3, which does not check that.
