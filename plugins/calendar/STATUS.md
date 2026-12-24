# Status of the calendar, 2026-12-24, 11:15 CET

**Now:** invitations by mail stand. Guests from outside get an email with an `invite.ics`, hear of changes and cancelling, and their answers come back from the organizer's mail (`src/invitations.rs`, `src/answers.rs`, `tests/invitations.rs`). Undo calls the email back for 30 seconds. Tried on a real server between two invented mailboxes; not with Gmail or Outlook. New table `mailbox`, new column `undo.mails`.

**For the storage of the lead:** the app only writes to guests with a mail address that do not carry `SCHEDULE-STATUS=1.2`, the mark for "told by the storage itself"; please keep it. `src/provider` stays the only place that touches `acloud::collections`; the handler of `COLLECTION_CHANGED` now sits in `src/around.rs`, because a plugin has one place for events.

**Pair:** server `73fdd82f`, SDK `ee75d9e`; checker, tests, check and build are green.

**Next:** `invitation` and `respond` for Mail, as ordered at 10:35. Then the first argument of `between`, `plan` and `cancel` goes as soon as `acloud::caller()` comes, and the pair with 0.84.

**Waits for:** nothing that holds me up.

**Questions:** in which language does a guest from outside read? Until `me().language` comes, the emails say their few fixed words in English and German; without an answer they take the language of the organizer from then on.
