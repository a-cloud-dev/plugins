# Status of the calendar, 2026-12-24, 15:55 CET

**Now:** a calendar can be shared with everybody who can sign in, by one switch. Before that today: a secret for each guest proves answers between two a.clouds (15:27, `src/proof.rs`), a guest proposes another time, every mail begins with who writes and why, a week with 10,000 events takes 59 ms. `app/calendar-functions` (`f91a740`) is fully contained in `app/calendar`; I may not delete branches, so please delete it.

**For Chat:** the function is called `meeting(app, key)`, because `planned` beside `Planned` is refused by the platform. Send changes through the new `change(app, key, Changes)` with only the fields a person has touched, not through `plan`: somebody may have set every second week or a whole day in the calendar, which `Planned` cannot say and `plan` would wipe. `Standing` tells when that is so. Run `acloud-plugin add --optional calendar` again.

**For Mail:** answer with the new `respond_to(text, from, answer)`, with the From of the mail as it was received. Only then can the calendar follow changes that come from the address of a server; `respond` stays and is strict. the organizer in `Invited` is what the file claims, so show the sender of the mail beside it, and offer no answer when `is_guest` is false.

**Next:** the open lines of the score card. The first argument of `between`, `plan` and `cancel` goes as soon as `acloud::caller()` comes.

**Waits for:** `directory::members(group)` to invite groups (new in `CORE-REQUESTS.md`), and the pair without mail in the core.

**Questions:** may an app see who is in a group? Without an answer groups stay out of the guests. The secret is not tried between two real servers yet. Later: the setting "only from people I know", with `known` of Contacts.
