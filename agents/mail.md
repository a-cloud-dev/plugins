# Mail, measured against Gmail
1. **From the kit instead of by hand:** `surface/list/menu.ts` → `surface.menu`; the five style sheets → `surface.css`, `color-scheme` goes; `KeysDialog` → window of `?`; "Undo" as `Toast` with `action`; confirm dialogs, labels with a new one, the bar for chosen rows.
2. **Then the look, screen by screen:** list (density, unread, hover actions, chips of files), conversation, writing window (small, large, full), search with its filters, settings. Phone: list, swipe, conversation, writing.
3. **Flows of every day** counted in clicks against Gmail: read and archive ten mails, answer with a file, find a mail of last year, snooze, undo sending.
Known and waiting for the core, leave them: DKIM key, word search, fetching from accounts elsewhere, administrators.

## From the lead, 27 December
Five tests in `page/writing.test.ts` can fail on a slow computer, because saving by itself or a message that goes away comes first. Mend them when you touch the writing window, without longer waits:
- "a draft with nothing but a hidden copy is kept" counts one save, the draft saves itself a second time.
- "what is being written stays while the person walks on" expects something unsaved, it is saved already.
- "a long time to call back…", "a message that could not be sent…", "sending works while a save is running…": the message or the window is gone already.
