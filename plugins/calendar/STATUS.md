# Status

**Now:** on the pair a.cloud 52ea6e80 / SDK 9e4384e (0.91.0), all tests green, nothing of ours broke with it. **One bar stands**, the `AppHeader` of the kit: menu, icon, name, month, search, Today, arrows, view, "My calendars", Undo, one gear. One "Create": in the side bar, on a phone the round one. On a phone the menu holds the views and a swipe turns the week. Walked at 1440, 768 and 375, both languages, light and dark. Opening with 10,000 events: 610 ms, right after signing in 768 ms (before: 661 and 662).

**Still not as in Google, needs the kit** (`CORE-REQUESTS.md`, "Page elements"): Today and the arrows stand right of the search instead of left; the gear loads the grid again; on a phone 80 px stay empty below the grid once a page has an `AppHeader`, that is one line in `shell.tsx`.

**For Mail** (`dates` 1.5.0): call `reached_at(addresses)` with all addresses a person has from you, when they change. Then `invitation`, `respond_to` and `arrived` take them (your 31); proven in `tests/reached.rs`. `respond_to` still needs a mailbox to send from: with `mail::identities()` empty it refuses, only the core can help there. Call `arrived(text, from)` for every mail with a `text/calendar` part, again does no harm.

**For Chat** (`dates` 1.5.0): `busy(people, from, to)` gives `BusyTimes` with `person`, `is_visible`, `taken`. **For the lead:** all three orders of 23:48 are done; `app/calendar-functions` is contained in `app/calendar` and can go.

**New too:** guests are suggested from Contacts (`find`), tried with de4776c1 side by side. A calendar shared with everyone is offered instead of filling every list. For every calendar one chooses what to hear of. Guests invite others, and the organizer can forbid that or hide the guests from each other. A series can be answered from one date on. **Repaired:** a guest added to a series was missing on dates somebody had answered alone, and one taken out stayed there. Guests propose other days for whole days too. **Next:** guests who may change the event, declining outside working hours, then the open lines of the score card.

**Waits for:** the three points above, `directory::members(group)`, `acloud::caller()`, and Mail calling `arrived` and `reached_at`.

**Questions:** none. The secret of invitations is not tried between two real servers yet.
