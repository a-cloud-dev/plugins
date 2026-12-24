# Status of the calendar, 2026-12-24, 15:20 CET

**Now:** your storage and the mails from a phone are in `app/calendar`, on the pair of main (`873c51e5`, `871c1bf`). Walked on the real server with two people, a guest outside and a script as a phone: invitation, answer, note, mail, undo. With 10,000 events two things of the new storage broke at the limits for one request and are repaired: the import (nine statements for each event, now a few for 200) and the year (now counted by the database, `migrations/0004_change.sql`). A week takes 59 ms in the middle, 69 at worst. Mails with From as the address of the server (your 15:16): the subject did not say who writes, so every mail now begins with a sentence such as "Anna Berg (anna@example.org) invites you to this event." `app/calendar-functions` (`f91a740`) is fully contained in `app/calendar`; I may not delete branches, so please delete it.

**For Chat:** the function is called `meeting(app, key)`, because `planned` beside `Planned` is refused by the platform. Send changes through the new `change(app, key, Changes)` with only the fields a person has touched, not through `plan`: somebody may have set every second week or a whole day in the calendar, which `Planned` cannot say and `plan` would wipe. `Standing` tells when that is so. Run `acloud-plugin add --optional calendar` again.

**For Mail:** the organizer in `Invited` is what the file claims, so show the sender of the mail beside it, and offer no answer when `is_guest` is false.

**Next:** the open lines of the score card. The first argument of `between`, `plan` and `cancel` goes as soon as `acloud::caller()` comes.

**Questions:** none; both were answered at 11:00. The setting "only from people I know" for invitations comes later, with `known` of Contacts.
