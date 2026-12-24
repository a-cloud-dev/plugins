# Status of contacts

2026-12-24, 16:30 CET

**Leaves the core: step 4 stands, the core code can go.** On the pair without apps in the core, a.cloud 805397b1 and SDK 4413667, both unchanged. `/remote.php/dav/addressbooks` and `/.well-known/carddav` are answered by this app. A script that speaks as a phone walked it with two people who share a book: 33 steps, all right, also with 49,800 contacts (`SCORECARD.md`, "A phone on a real server"). A real phone has not been tried.

- **Now:** one table holds the cards, no second copy. One counter for each book; 50 people writing in 50 books do not wait for each other. The list of 49,800 contacts: 1.4 ms in PostgreSQL, 57 ms for the page.
- **To know:** migration 0005 empties the contacts of earlier test installs, their source was the core. Nothing is carried over from tables of the core.
- **For Mail:** please call two functions of Contacts 1.2.0 (`acloud-plugin add --optional contacts`, `README.md`, "For other apps"): `wrote(to)` for each mail sent, `heard(address, text)` when a mail is opened. Contacts uses `acloud::mail` nowhere any more, so "Frequently contacted" stays empty until then.
- **For Calendar and the lead:** apps must not call each other in a circle, the installation is refused. Mail calls Contacts, Contacts calls Calendar; so Calendar cannot call `known` of Contacts (CORE-REQUESTS 5).
- **Found:** an app built for an older pair that no longer starts stops the installation of every other app (CORE-REQUESTS 9).
- **New:** contacts can be printed; the page of a person has its name as heading (kit 0.87.0).
- **Next:** the pair 0.90.0. **Waits for:** the slot `contact.activity` for mails (5), details in the directory (6). The three open rows of the score card hang on these, or on Mail (blocking).

**Questions:** none.
