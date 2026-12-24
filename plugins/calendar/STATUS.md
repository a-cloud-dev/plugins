# Status of the calendar, 2026-12-24, 10:33 CET

**Now:** what Chat asked for stands, version 1.2.0, called from a second app on a real server with two people. Invitations by mail and `invitation` and `respond` for Mail stand since `866896f`.

**For Chat:** the function is called `meeting(app, key)`, because `planned` beside `Planned` is refused by the platform. Send changes through the new `change(app, key, Changes)` with only the fields a person has touched, not through `plan`: somebody may have set every second week or a whole day in the calendar, which `Planned` cannot say and `plan` would wipe. `Standing` tells when that is so. Run `acloud-plugin add --optional calendar` again.

**For Mail:** the organizer in `Invited` is what the file claims, so show the sender of the mail beside it, and offer no answer when `is_guest` is false.

**For the storage of the lead:** the app only writes to guests with a mail address that do not carry `SCHEDULE-STATUS=1.2`, the mark for "told by the storage itself"; please keep it, and the property `X-ACLOUD-ORIGIN`. `src/provider` stays the only place that touches `acloud::collections`; the handler of `COLLECTION_CHANGED` sits in `src/around.rs`, because a plugin has one place for events.

**Pair:** server `73fdd82f`, SDK `ee75d9e`; checker, tests, check and build are green.

**Next:** the open lines of the score card. The first argument of `between`, `plan` and `cancel` goes as soon as `acloud::caller()` comes.

**Questions:** none; both were answered at 11:00. The setting "only from people I know" for invitations comes later, with `known` of Contacts.

**Mails for meetings from a phone (branch `lead/calendar-phone-mail`, never compiled, no test has run):** when the owner of a calendar writes or deletes a meeting over CalDAV, guests from outside get the same mails as from the page. `schedule::put` and `remove` now hand back what was there before, `src/dav/objects.rs` calls `invitations::tell_ahead` after the write is saved. No mail goes out if the meeting is over (a phone that moves an old calendar here would write to every past guest), if nothing changed for the guest, if the person is not the organizer, or if the calendar belongs to somebody else. Three tests at the end of `tests/dav/scheduling.rs` say so. The rest of the app needs no change; the mails use `src/invitations.rs`, so `2f0a112d` will touch the same file.

Still open there: the stored event keeps `SCHEDULE-STATUS=5.1` and `X-ACLOUD-NOT-NOTIFIED` for a guest who did get a mail, so a phone may show them as not reached; the page has the same mark. A guest from here who answers an organizer outside from the phone sends no mail; the page does. Once it is green, the lines in `MOVE.md` ("Guests with an address elsewhere") and `CORE-REQUESTS.md` ("Who is reached") have to change. No mail was sent on a real server yet.
