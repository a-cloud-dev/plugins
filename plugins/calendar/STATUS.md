# Status of the calendar, 2026-12-24, 15:32 CET

**Now:** your order of 15:27 is built (`src/proof.rs`, `tests/proof.rs`): every guest gets a mail and a secret of their own, an answer counts with it or from the guest, a change with it and the first From, or from the organizer. **One thing differs from your words:** the secret is not stored hashed at the organizer. Every later change has to carry it again, which a hash cannot give back, so it is derived (HMAC-SHA256 of event and guest) from a random key for each organizer. Whoever reads the database of an organizer could compute it. The guest keeps it readable too, to send it back. New crates: `hmac`, `sha2`, `subtle`. Also new: a guest proposes another time, the organizer takes it with one click; every mail begins with who writes and why; a week with 10,000 events takes 59 ms, at worst 69. `app/calendar-functions` (`f91a740`) is fully contained in `app/calendar`; I may not delete branches, so please delete it.

**For Chat:** the function is called `meeting(app, key)`, because `planned` beside `Planned` is refused by the platform. Send changes through the new `change(app, key, Changes)` with only the fields a person has touched, not through `plan`: somebody may have set every second week or a whole day in the calendar, which `Planned` cannot say and `plan` would wipe. `Standing` tells when that is so. Run `acloud-plugin add --optional calendar` again.

**For Mail:** answer with the new `respond_to(text, from, answer)`, with the From of the mail as it was received. Only then can the calendar follow changes that come from the address of a server; `respond` stays and is strict. the organizer in `Invited` is what the file claims, so show the sender of the mail beside it, and offer no answer when `is_guest` is false.

**Next:** the open lines of the score card. The first argument of `between`, `plan` and `cancel` goes as soon as `acloud::caller()` comes.

**Questions:** is the derived secret fine for you? Without an answer it stays. Not tried between two real servers, only with the test kit. Later: the setting "only from people I know", with `known` of Contacts.
