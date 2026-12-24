# Status

**Now:** on the pair a.cloud 52ea6e80 / SDK 9e4384e (0.91.0), all tests green, nothing of ours broke with it. **One bar stands**, the `AppHeader` of the kit: menu, icon, name, month, search, Today, arrows, view, "My calendars", Undo, one gear. One "Create": in the side bar, on a phone the round one. On a phone the menu holds the views and a swipe turns the week. Walked at 1440, 768 and 375, both languages, light and dark. Opening with 10,000 events: 610 ms, right after signing in 768 ms (before: 661 and 662).

**Still not as in Google, needs the kit** (`CORE-REQUESTS.md`, "Page elements"): Today and the arrows stand right of the search instead of left; the gear loads the grid again; on a phone 80 px stay empty below the grid once a page has an `AppHeader`, that is one line in `shell.tsx`.

**For Mail:** call `arrived(text, from)` of `dates` 1.4.0 for every mail with a `text/calendar` part, From as it was received. It enters answers, proposals, changes and cancelling, and says whether anything changed; calling it again does no harm. Answer an invitation with `respond_to(text, from, answer)`. Until Mail calls `arrived`, answers do not come in by themselves.

**For the lead:** `app/calendar-functions` is contained in `app/calendar` and can go.

**New too:** a calendar shared with everyone no longer lands in every list; it is offered, and each person ticks it. For every calendar one chooses what to hear of. **Next:** the open lines of the score card.

**Waits for:** the three points above, `directory::members(group)`, `acloud::caller()`, and Mail calling `arrived`.

**Questions:** Suggestions from Contacts cannot be built: Contacts calls `between` of the calendar, so the calendar may not call Contacts (circle). May both directions be allowed for optional apps, or should Contacts drop `between`? Without an answer the calendar keeps suggesting the directory and guests invited before. The secret of invitations is not tried between two real servers yet.
