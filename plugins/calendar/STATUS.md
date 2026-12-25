# Status

**Now:** version 3.4.0 on the pair a.cloud 4e3818f9 / SDK 711f257 (0.92.0), all tests green. Guests may change an event when the organizer allows it; invitations outside of the working hours are declined on wish. **The `Spacer` is mended, thank you:** Today and the arrows stand on the left; looked at in the browser, 1440 light and dark, 375: the grid has its full height.

**Order of 01:42 is done:** people of one a.cloud invite and answer each other without a mail server, also under addresses given with `reached_at`; an address of two people counts for neither; `respond_to` needs a mailbox only for an organizer whose event is not here; "Gets no email" stands only where that is so. Repaired with it: a guest invited by mail before the address was known would have got a cancellation at the next change. Proven in `tests/reached.rs`, not tried beside the real Mail.

**For Mail** (`dates` 1.5.0): call `reached_at(addresses)` with all addresses a person has from you, when they change, and `arrived(text, from)` for every mail with a `text/calendar` part, again does no harm. **For Chat:** `busy(people, from, to)` gives `BusyTimes`.

**New too:** guests are suggested from Contacts (`find`), tried with de4776c1 side by side. A calendar shared with everyone is offered instead of filling every list. For every calendar one chooses what to hear of. Guests invite others, and the organizer can forbid that or hide the guests from each other. A series can be answered from one date on. **Repaired:** a guest added to a series was missing on dates somebody had answered alone, and one taken out stayed there. Guests propose other days for whole days too. **Next:** the pieces proven by tests only, in the browser.

**Round before the release:** the fresh cloud, the update with data and speed are done, numbers in `SCORECARD.md`. Mended: an import of 20,000 events failed, the year failed with 1,000 endless series. **The secret between two real servers holds:** invited, answered, changed and called off by mail between two clouds; forged or strange mail changed nothing. Found on the way: people invited here got no reminder at all, and declined events still rang. **For all:** a page that makes more than 60 calls in 10 s is stopped by a.cloud; whoever loads again on every change should look at that, ours is in `page/pace.ts`.

**Waits for:** `directory::members(group)`, `acloud::caller()`, and Mail calling `arrived` and `reached_at`.

**Questions:** none.
