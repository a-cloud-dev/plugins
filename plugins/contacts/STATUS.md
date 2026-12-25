# Status of contacts

2026-12-25, 02:18 CET

**Leaves the core: step 4 stands, the core code can go.** On the pair without apps in the core, a.cloud 4e3818f9 and SDK 711f257 (0.92.0), both unchanged. `/remote.php/dav/addressbooks` and `/.well-known/carddav` are answered by this app. A script that speaks as a phone walked it with two people who share a book: 33 steps, all right, also with 49,800 contacts (`SCORECARD.md`, "A phone on a real server"). A real phone has not been tried.

- **Now:** one table holds the cards, no second copy. One counter for each book; 50 people writing in 50 books do not wait for each other. The list of 49,800 contacts: 1.4 ms in PostgreSQL, 57 ms for the page.
- **To know:** migration 0005 empties the contacts of earlier test installs, their source was the core. Nothing is carried over from tables of the core.
- **Suggestions, for Calendar, Mail and all:** `find(words, how_many)` of Contacts now also finds people one wrote to and has not saved, the most written to first, and without words gives those. Same signature, nothing to rebuild. `birthdays(from, to)` is there for Calendar. See `README.md`, "For other apps".
- **Settled by the lead:** Contacts calls nobody. The meetings and mails of a person wait for the slot `contact.activity` (CORE-REQUESTS 5).
- **Found, may concern every app:** a text over the limit of an element stops the whole page. One very long value from a phone closed the list for all who share the book; an index of PostgreSQL also refuses text over 2,700 bytes. Both mended here and tested on every page. Also: an app built for an older pair that no longer starts stops the installation of every other app (CORE-REQUESTS 8, 9).
- **New:** on 0.92.0 all tests are green, the phone script and every page too; nothing broke. An old app that no longer fits does not stop this one any more, tried; its own page only says "Something went wrong" (CORE-REQUESTS 9). Typing on a slow server keeps every letter, the drawer closes on a press. Version 0.2.0. No settings for an administrator are needed. Walked together with the real Mail 1a98ea30 and Calendar 80b11eb2 on 5f1b2d60 / 7577993: suggestions in both, "Other contacts", "Frequently contacted" and numbers from signatures all work (`SCORECARD.md`, "With Mail and Calendar"). A contact holds 500 values of a kind.
- **Next:** the score card. **Waits for:** the slot for mails and meetings (5), details in the directory (6); blocking belongs to Mail.

**Questions:** none.
