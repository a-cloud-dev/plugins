# Status of the calendar, 2026-12-24, 09:30 CET

**Now, for the lead:** the module stands, it is `src/provider`, the only place that touches `acloud::collections`. Its functions: `calendars, create, update, delete, leave`; `shares, grant, revoke`; `get, one, events_of, between, titled`; `Batch` with `add, replace, remove, quietly, apply`; `relocate`; `respond`; `my_addresses, addresses, free_times`. It calls out only twice: `around::changed(calendar)` and `around::remind(reminder)`. What shows through its types: iCalendar text in `Stored.data`, an etag, `acloud::sharing::Grantee`. `tests/provider.rs` says what it does for a person; only `tests/common/core.rs` touches the test kit of the core. Moving into a calendar somebody else has shared works now; without the right to write there it is refused before anything changes.

**Now, for Chat, Contacts, Mail and Projects:** the functions for other apps stand: `acloud-plugin add --optional calendar`, then `between`, `plan`, `cancel`, `calendars` and the event `DATES_CHANGED`; how to use them is in `README.md`, "For other apps". Proven with a second app on a real server and two people: a guest gets the key too, series come as single dates over the change of the clock, a month takes 26 ms, a year with 868 dates 59 ms. Meetings Chat planned before keep their key, as `<uuid>@chat`. For people of the same a.cloud the address of a guest is their account name, not a mail address; the core gives none.

**Pair:** server `73fdd82f`, SDK `ee75d9e`; checker, tests, check and build are green. Speed measured on `7d7c1397`: 10,000 events, every view in at most 60 ms and the search in at most 78 ms, opening in 573 ms (median of six), import in 2.8 s (46 s before).

**Next:** the pair with 0.84 as soon as you name it, in a commit of its own. Then the open lines of the score card that need no core, and the rest of the first ten disappointments (`SCORECARD.md`): three need the core, tasks are not planned.

**Waits for:** nothing that holds me up. A `NavItem` draws the open page anew and with it the surface, so "Find a time" stays inside the grid (`CORE-REQUESTS.md`). New there: the core always writes notices of plugins in English.

**Questions:** a function cannot learn which app calls it, so each app says its own name as the first argument; without an answer it stays so until the SDK tells (`CORE-REQUESTS.md`, "Between apps"). `DATES_CHANGED` is about a calendar, not a person, because only the storage knows who sees one; without an answer it stays so.
