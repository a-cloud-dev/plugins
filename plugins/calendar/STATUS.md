# Status of the calendar, 2026-12-24, 14:12 CET

**Now:** `lead/calendar-storage` and `lead/calendar-phone-mail` are merged, on server `873c51e5` and SDK `871c1bf`; 162 Rust and 230 page tests, checker, check and build are green. Not yet walked on a real server, that is next. Repaired in the mails from a phone: the organizer was invited to their own meeting. Added: an answer given on a phone reaches an organizer outside, a guest who gets a mail is no longer marked as not told, and a note with an answer reaches an organizer of the same a.cloud and no other guest.

**For Chat:** the function is called `meeting(app, key)`, because `planned` beside `Planned` is refused by the platform. Send changes through the new `change(app, key, Changes)` with only the fields a person has touched, not through `plan`: somebody may have set every second week or a whole day in the calendar, which `Planned` cannot say and `plan` would wipe. `Standing` tells when that is so. Run `acloud-plugin add --optional calendar` again.

**For Mail:** the organizer in `Invited` is what the file claims, so show the sender of the mail beside it, and offer no answer when `is_guest` is false.

**Next:** the walk on the server with two people and a script that speaks as a phone, the times with 10,000 events on the own tables, then the open lines of the score card. The first argument of `between`, `plan` and `cancel` goes as soon as `acloud::caller()` comes.

**Questions:** none; both were answered at 11:00. The setting "only from people I know" for invitations comes later, with `known` of Contacts.
