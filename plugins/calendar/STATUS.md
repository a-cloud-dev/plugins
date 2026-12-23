# Status of the calendar, 2026-12-23, 23:35 CET

**Now:** on the correction release, server `a2f98fe7` and SDK `8e4924b`; checker, tests, check and build are green. The grid fills the whole page, links in events open, an import invites nobody by itself. New: 12 or 24 hours by choice, the side bar with month and calendars is open from the start, "Create" is one click at every size, the list names the month. Time spent goes by week or month, by calendar or colour; an event may end in another zone than it starts; all own calendars come in one file. Repaired: filled buttons turned white under the mouse. Store pictures taken again.

**Repaired in the review:** a hit of the search in a hidden calendar was not seen, now its calendar is shown; on a touch screen the title of a new event lost the cursor; the small card stood over the edge in the day view; on a phone a tap on a day of the month shows the day, and "Create" takes that day. An event that was called off asked its guests for an answer and counted as busy; now it does neither and goes with one click. The schedule ended after 14 days, now it goes on for a year by scrolling; leaving the settings with changes asks first. On paper long words ran into the next day and the year had no weekdays; repaired. axe-core over every view and dialog found one real fault, the list of keys could not be scrolled by keyboard; repaired. Every window was gone through by click and by key: the settings opened without the focus, the question about a series did not take Enter, `Ctrl` `S` did nothing in two windows, and Enter after a guest's name saved the event without the guest; repaired. When two people saved one event at the same moment, or the network was gone, everything written in the editor was lost; now "Open again" brings it back, and the editor says when somebody else changed the event.

**Speed, measured on `7d7c1397`:** 10,000 events, every view in at most 60 ms and the search in at most 78 ms, opening in 573 ms (median of six), import in 2.8 s (46 s before).

**Next:** the review has been through every main task, with two people, three sizes and both languages. What is still clearly behind needs the core or is not to be built; open for the next review of the lead.

**Waits for:** nothing that holds me up. A `NavItem` draws the open page anew and with it the surface, so "Find a time" stays inside the grid (`CORE-REQUESTS.md`). New there: the core sends the bundle of a page uncompressed, and it always writes notices of plugins in English.

**Questions:** none. Focus time and out of office stay out, as answered.
