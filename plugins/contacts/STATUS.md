# Status of contacts

2026-12-24, 14:40 CET

**Leaves the core: step 4 stands, the core code can go.** On a.cloud efc3b144, SDK 871c1bf, both unchanged. `/remote.php/dav/addressbooks` and `/.well-known/carddav` are answered by this app. A script that speaks as a phone walked it with two people who share a book: 33 steps, all right, also with 49,800 contacts (`SCORECARD.md`, "A phone on a real server"). A real phone has not been tried.

- **Now:** one table holds the cards, no second copy. One counter for each book; 50 people writing in 50 books do not wait for each other. The list of 49,800 contacts: 1.4 ms in PostgreSQL, 57 ms for the page.
- **To know:** migration 0005 empties the contacts of earlier test installs, their source was the core. Nothing is carried over from tables of the core.
- **Found:** an app built for an older pair that no longer starts stops the installation of every other app (CORE-REQUESTS 9). It hits every test server that still has the old calendar.
- **Next:** the score card again: title as heading of the content, then the rows that are worse or missing.
- **Waits for:** nothing.

## Questions

1. Undo as a message at the edge (`Toast` with action), as Google shows it? If nobody replies: it stays in its line until a `Toast` goes with its page (CORE-REQUESTS 8).
