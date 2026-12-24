# Status of contacts

2026-12-24, 23:14 CET

**Leaves the core: step 4 stands, the core code can go.** On the pair without apps in the core, a.cloud 52ea6e80 and SDK 9e4384e (0.91.0), both unchanged. `/remote.php/dav/addressbooks` and `/.well-known/carddav` are answered by this app. A script that speaks as a phone walked it with two people who share a book: 33 steps, all right, also with 49,800 contacts (`SCORECARD.md`, "A phone on a real server"). A real phone has not been tried.

- **Now:** one table holds the cards, no second copy. One counter for each book; 50 people writing in 50 books do not wait for each other. The list of 49,800 contacts: 1.4 ms in PostgreSQL, 57 ms for the page.
- **To know:** migration 0005 empties the contacts of earlier test installs, their source was the core. Nothing is carried over from tables of the core.
- **Suggestions, for Calendar, Mail and all:** `find(words, how_many)` of Contacts now also finds people one wrote to and has not saved, the most written to first, and without words gives those. Same signature, nothing to rebuild. `birthdays(from, to)` is there for Calendar. See `README.md`, "For other apps".
- **For the lead, a decision I took, and the answer to the question of Calendar:** apps that call each other are still refused, also when optional. Calendar is to call Contacts, so Contacts calls Calendar no more, and nobody else: the meetings left the page of a person. They had shown nothing since Calendar offers `dates` in place of `api`. Back with the slot `contact.activity` (CORE-REQUESTS 5). Say so if you want it the other way round.
- **Found:** an app built for an older pair that no longer starts stops the installation of every other app (CORE-REQUESTS 9).
- **New:** one column, no word above the card, an arrow back on a phone; contacts can be printed.
- **Next:** the score card. **Waits for:** the slot for mails and meetings (5), details in the directory (6); blocking belongs to Mail; one pair for Mail and Contacts, to walk both together (Mail is on the pair with services).

**Questions:** none.
