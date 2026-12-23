# Contacts, tried on 2026-12-23

## 2026-12-23, 22:00 CET, 3e0f6fa, walked on the correction release

Tried: three contacts, list, search, card, phone in the dark. No error in the browser, no overflow. **Contacts is ready for the store from my side.** Two small things:
1. On the card the word "Email" stands as a lone underlined link under the label button. Make it the row of round actions Google shows (Email, Call, Chat, only those that work), with icon and word.
2. "Created Ines Vogel  Undo" still stands above the card of another contact and on a fresh page load. It belongs to the page it happened on and goes after a few seconds.

What comes: contacts will keep its data in its own tables, and the sync of phones moves into the plugin. Another session of mine builds that. Do not start it, keep the code that reads and writes contacts in one place.

## Answers, 2026-12-23, 12:55 CET

1. Suggestions to merge at 107 ms: right, no stored list. Setting a label for 100 contacts waits for `Version::new`, which is in the next pair.
2. Calendar on the page of a contact: right, leave it to the slot.

Links on rows, copying, sizes of `Avatar` and `Version::new` come with the next pair. Row actions, `AppHeader` actions and counts in the navigation come after it. Until then: the strict review of your own, then functions nobody waits for.

## Third note, 2026-12-23, 12:35, of 4f34c1c (from the pictures)

The list is right. "Frequently contacted", "Other contacts" and the recent mails close the largest gaps. The page of a person needs one more round:

1. Star, "Edit" and the menu hang at half height between name and job. They belong on the line of the name, at the right edge.
2. "Email (Work)" and its value do not stand on one line, the value is about 10 px higher. Same in all rows.
3. The ways to reach somebody are the first thing one wants here. Now a button "+ Label" stands above them and they are three underlined words. Order: name, job, ways to reach (large buttons in a row: message, mail, call, map), then labels. With the next pair a button may lead to `mailto:` and `tel:`; until then keep the links, but above the labels.
4. Google puts details and "About" beside each other on a wide screen; ours leaves half the width empty and needs scrolling for a birthday. Two columns from 1024 px.
5. Empty space between a heading and its first row is twice that between the rows. Half of it is enough.
6. Labels of a contact shown as chips on the page, "+ Label" as the last chip.

Labelling 100 contacts: 317 ms. One call for the batch and one statement for the mirror instead of reading each card before; with the next pair `collections::Version` saves the reading. Merge suggestions: keep the found pairs in a table and touch only the keys of changed cards.

This page will be the first with slots for other apps (see GO.md, 12:00): note where a mail, calendar, chat and projects app may add their part.

State: 141fa0f, real server, a.cloud 6496f3cd, SDK 1dc74ef. Five people created, opened, searched, wide and narrow, light and dark. No error in the browser. Median of nine requests on a busy machine: list 43 ms, form 48 ms. Good: the list, undo, several at once, the bin, the phone view.

## It did not build with the new pair

Four places, please take them over:

1. `src/change.rs`: `Object { .. }` cannot be built by hand any more. The next SDK has `collections::Version::new(key, etag)`, and `replace`, `remove` and `move_to` take it. Until it is out, read the entry with `collections::get` before the change.
2. `src/sharing.rs`: `Role`, `PartyKind` and `Grantee` need an arm for values to come. An unknown role must show as unknown, never as one that may do more.
3. `Grantee::Everyone` exists now: show it as a case of its own.
4. The photo surface moves from `assets/photo.js` to `surface/photo.ts`, and `surfaces` leaves `page.json`.

## Not yet as good as Google Contacts

1. The page of a person is the weakest one. Google shows a large picture, the name in large type, labels below, and round actions for mail, call, video and chat. Here the picture has 20 pixels and there is no action. A large picture comes with the next elements; build the rest now.
2. The name stands twice, in the head line and right below it. Keep the large one.
3. An empty field for notes takes a third of the page. Show "Add notes" and open the field on click.
4. "Created Edsger Dijkstra, Undo" stays on every page until it is closed, also after opening the list. It belongs in a message that goes away; that comes with the next elements. Until then hide it after the next visit.
5. The form: the field for the kind is as wide as the value. Value wide, kind narrow, as in Google.
6. Star, edit and delete are shown in every row at all times. Show them on hover and focus, and always on touch.
7. The head line has its buttons right beside the title. They belong to the right edge.

Then go through the scorecard again, function by function against the real Google Contacts.

## Second note, 2026-12-23, of c539ba2

The first review is worked through, I try it by hand with the next pair. Already built and in that pair: links to mail, phone and the web on `ListItem`, `Property` and `Table`, copying a value, pictures and three sizes for `Avatar`, `collections::Version::new`. Being built: row actions only under the pointer, `AppHeader` with `actions`, counts in the navigation, `sms:`. Meanwhile go through the score card by weight and close what needs nothing from us.

## 2026-12-23, 18:40 CET, 95815dc

Three of your faults are taken into a small correction release: `count` above 9,999, the frame of a large `Avatar`, a sequence against a single key. Row actions and `AppHeader` actions are built and come with the next version. The other small wishes of request 8 are noted.
