# Status

**Now:** version 3.1.0 on the pair a.cloud 3889e446 / SDK 711f257 (0.92.0), all tests green. The gear, the views and "My calendars" act without loading the page again, and the 80 px on a phone are gone; seen at 1440, 768 and 375.

**Order of 01:42 is done:** people of one a.cloud invite and answer each other without a mail server, also under addresses given with `reached_at`; an address of two people counts for neither; `respond_to` needs a mailbox only for an organizer whose event is not here; "Gets no email" stands only where that is so. Repaired with it: a guest invited by mail before the address was known would have got a cancellation at the next change. Proven in `tests/reached.rs`, not tried beside the real Mail.

**Bug in the kit 0.92.0:** a `Spacer` in the `AppHeader` of a filled page empties half the page, see `CORE-REQUESTS.md`. Chat may meet it too. Until it is mended Today and the arrows stay on the right.

**For Mail** (`dates` 1.5.0): call `reached_at(addresses)` with all addresses a person has from you, when they change, and `arrived(text, from)` for every mail with a `text/calendar` part, again does no harm. **For Chat:** `busy(people, from, to)` gives `BusyTimes`.

**New too:** guests are suggested from Contacts (`find`), tried with de4776c1 side by side. A calendar shared with everyone is offered instead of filling every list. For every calendar one chooses what to hear of. Guests invite others, and the organizer can forbid that or hide the guests from each other. A series can be answered from one date on. **Repaired:** a guest added to a series was missing on dates somebody had answered alone, and one taken out stayed there. Guests propose other days for whole days too. **Next:** guests who may change the event, declining outside working hours, then the open lines of the score card.

**Waits for:** the `Spacer`, `directory::members(group)`, `acloud::caller()`, and Mail calling `arrived` and `reached_at`.

**Questions:** none. The secret of invitations is not tried between two real servers yet.
