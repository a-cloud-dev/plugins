# Status of the calendar, 2026-12-24, 10:33 CET

**Now:** what Chat asked for stands, version 1.2.0, called from a second app on a real server with two people. Invitations by mail and `invitation` and `respond` for Mail stand since `866896f`.

**For Chat:** the function is called `meeting(app, key)`, because `planned` beside `Planned` is refused by the platform. Send changes through the new `change(app, key, Changes)` with only the fields a person has touched, not through `plan`: somebody may have set every second week or a whole day in the calendar, which `Planned` cannot say and `plan` would wipe. `Standing` tells when that is so. Run `acloud-plugin add --optional calendar` again.

**For Mail:** the organizer in `Invited` is what the file claims, so show the sender of the mail beside it, and offer no answer when `is_guest` is false.

**For the storage of the lead:** the app only writes to guests with a mail address that do not carry `SCHEDULE-STATUS=1.2`, the mark for "told by the storage itself"; please keep it, and the property `X-ACLOUD-ORIGIN`. `src/provider` stays the only place that touches `acloud::collections`; the handler of `COLLECTION_CHANGED` sits in `src/around.rs`, because a plugin has one place for events.

**Pair:** server `73fdd82f`, SDK `ee75d9e`; checker, tests, check and build are green.

**Next:** the open lines of the score card. The first argument of `between`, `plan` and `cancel` goes as soon as `acloud::caller()` comes.

**Questions:** none; both were answered at 11:00. The setting "only from people I know" for invitations comes later, with `known` of Contacts.
