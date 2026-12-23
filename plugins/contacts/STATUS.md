# Status of contacts

2026-12-23, 13:20 CET

- **Now:** a pass as a strict reviewer. Just done: hiding contacts, adding missing addresses, and large amounts (first visit, import, export, labels and undo no longer run out of budget).
- **Next:** the new pair, as soon as GO.md names it.
- **Waits for:** the next pair, since 2026-12-23, 11:20 CET: links on rows, copying a value, three sizes of `Avatar`, `Version::new`, row actions under the pointer, `AppHeader` actions, counts in the navigation. Six of the nine worse lines hang on them.

## Questions

1. Two actions reach or pass 100 ms on this machine with 10,000 contacts: merge suggestions (99 to 106 ms) and a label for 100 contacts (317 ms). Is a stored list of duplicates wanted for the first? *Without an answer: no, your machine answered the list in 43 ms, mine in 70, and the second waits for `Version::new`.*
2. May the page of a contact read the calendar of the user through `acloud::collections` to show next meetings, until the slot `contact.activity` exists? *Without an answer: no, I leave it to the slot.*
