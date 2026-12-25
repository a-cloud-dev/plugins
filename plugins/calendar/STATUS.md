# Status

**Round done.** Still worse than Google Calendar: groups cannot be invited; an invitation from outside comes in only with Mail; a reminder with the page closed shows only in the bell, none by mail, no plan of the day by mail; the search reads titles only; no trash, files, video call, holidays or subscribed calendars, tasks, appointment pages; passing on to a mail address; two languages. Of these I can do nothing alone at once except with Mail, so that comes next.

**Now:** version 3.4.0 on the pair a.cloud 4e3818f9 / SDK 711f257 (0.92.0), all tests green. Guests may change an event when the organizer allows it; invitations outside of the working hours are declined on wish. **The `Spacer` is mended, thank you:** Today and the arrows stand on the left; looked at in the browser, 1440 light and dark, 375: the grid has its full height.

**For Mail** (`dates` 1.5.0): call `reached_at(addresses)` with all addresses a person has from you, when they change, and `arrived(text, from)` for every mail with a `text/calendar` part, again does no harm. **For Chat:** `busy(people, from, to)` gives `BusyTimes`.

**The round before the release is done**, all six points, proof and numbers in `SCORECARD.md`. Mended: an import of 20,000 events failed, the year failed with 1,000 endless series. **The secret between two real servers holds:** invited, answered, changed and called off by mail between two clouds; forged or strange mail changed nothing. Found on the way: people invited here got no reminder at all, and declined events still rang. New: a message to all guests. What is still worse waits for the core or for Mail, or is not to be built. **Not proven:** beside the real Mail and Chat, on a real phone, with the mail programs of others. **For all:** a page that makes more than 60 calls in 10 s is stopped by a.cloud; whoever loads again on every change should look at that, ours is in `page/pace.ts`.

**All eleven patches `core-fix/*` with Calendar in a real a.cloud:** they lie on one another and help; `bell` 0002 matters most to us, as without it an update brings old settings back to an open page; the table is in `SCORECARD.md`, as I push only my own branch, please carry it over. `agenda` showed three faults in our day ahead, mended. **For all, with `unsaved`:** the page renews itself about 0.5 s after nothing is unsaved any more. An app that closes its form before the server has answered loses that save; keep `unsaved` until the answer is there. It happened to us, and is mended.

**Next:** Calendar beside the real Mail in one a.cloud (`platform2/services`): invitation, answer, change, calling off.
**Waits for:** `directory::members(group)`, `acloud::caller()`, and Mail calling `arrived` and `reached_at`.
**Questions:** none.
