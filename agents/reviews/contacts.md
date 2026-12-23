# Contacts, tried on 2026-12-23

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
