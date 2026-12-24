# Status of the calendar, 2026-12-24, 12:00 CET

**Now:** `invitation(text)` and `respond(text, answer)` stand in `src/api.rs`, version 1.1.0, called from a second app on a real server. Mail can start; `README.md` says what each field means. Invitations by mail stand too: guests from outside get an email with an `invite.ics`, their answers come back from the organizer's mail, Undo calls an email back for 30 seconds. Tried between two invented mailboxes, not with Gmail or Outlook.

**For Mail:** the organizer in `Invited` is what the file claims, so show the sender of the mail beside it, and offer no answer when `is_guest` is false.

**For the storage of the lead:** the app only writes to guests with a mail address that do not carry `SCHEDULE-STATUS=1.2`, the mark for "told by the storage itself"; please keep it, and the property `X-ACLOUD-ORIGIN`. `src/provider` stays the only place that touches `acloud::collections`; the handler of `COLLECTION_CHANGED` sits in `src/around.rs`, because a plugin has one place for events.

**Pair:** server `73fdd82f`, SDK `ee75d9e`; checker, tests, check and build are green.

**Next:** the open lines of the score card. The first argument of `between`, `plan` and `cancel` goes as soon as `acloud::caller()` comes.

**Questions:** 1. In which language does a guest from outside read? Without an answer: English and German until `me().language` comes, then the language of the organizer. 2. Should invitations from outside stand in the calendar before they are answered, as with Google? Without an answer: no, a stranger could fill the calendar.
