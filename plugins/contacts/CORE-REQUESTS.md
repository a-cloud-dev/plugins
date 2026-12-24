# Requests to the core

What the platform cannot do yet and this plugin needs, most costly first. Nothing of it is worked around. State: SDK ee75d9e, a.cloud 73fdd82f.

Delivered with this pair and in use here: links to mail addresses, numbers and web pages on cells, `Property` and `ListItem`, pictures and sizes of `Avatar`, `copy`, `count` on `NavItem`, `collections::Version::new`; since the correction release also counts of any size, a large `Avatar` beside a text, and sequences like `g s` beside `s`. An action on `Toast` is there too; the undo stays in its own line, for the reason in number 8.

Numbers 1 to 3 (row actions under the pointer, buttons in the head, short messages) are delivered with 0.76.0, buttons that lead to `mailto:`, `tel:` and `sms:` with 0.77.0, all in use here; the others keep their numbers.

## 4. Share an address book with everyone

- **What:** `Grantee::Everyone` exists, but `collections::grant` refuses it for calendars and address books.
- **What a person notices:** an address book for the whole house needs a group with everybody in it.
- **Wanted:** `collections::grant(id, &Grantee::Everyone, role)`.

## 5. Open a mail in the mail plugin

- **What:** `acloud::mail` gives the conversations with a person, and no address under which the mail plugin shows one.
- **What a person notices:** the recent mails on the page of a contact can be read as a line and not opened; in Google Contacts one click opens them.
- **Wanted:** `thread.path`, or an exported `mail::open(thread) -> path`. The same for "write to these people": a way into the mail plugin that takes hundreds of recipients, which a `mailto:` link cannot hold.
- **Seen besides:** whoever has no mailbox and whoever did not allow it look the same to a plugin (`NotFound`, `Denied`), so the page can only name both.

## 6. More of the directory

- **What:** `acloud::directory` gives a name for a person, and no mail address, phone number, title or photo.
- **What a person notices:** colleagues cannot be opened or saved as contacts from the directory.
- **Wanted:** the fields a person allows others to see, and a search over them.

## 7. Print

- **What:** no element starts printing. The script of a `Surface` can, but only for what it draws itself.
- **What a person notices:** printing takes the browser's own command, which prints the navigation too.
- **Wanted:** `<PrintButton label />` and a style sheet for paper that leaves the navigation and the buttons out.

## 8. Small ones

- The title line as a heading of the content (GO.md, 24 Dec, 09:00): `AppHeader` and the `title` of a `Page` are both drawn as a bar with a surface and a line, which stays while the page scrolls. Only `fill` leaves it out, and that takes the padding and the readable width too. There is no other element for a heading of the first level. Wanted: `Page` and `AppHeader` draw the title of a page without a file as such a heading, buttons at its right edge, and `Page` takes actions for the bar at the top (Save, Edit, what is done with a selection).
- A `Dialog` opened from a `Menu` gives the focus to the whole page when it closes; opened by a button it goes back to the button. Wanted: back to the button of the menu.
- On a phone the new round button lies over the arrow to the next page of a `Table` until the page is scrolled to its end. Wanted: the row with the pages keeps clear of it.
- After a reload on a phone the bar shows only the magnifier, not the words searched for. This app says them in the title of the page.
- For people who do not see the page: the title of `AppHeader` is not a live region, so the number of hits ("Contacts (12)") is never said (`live` exists in the element and is not set). A `Text` that is said when it changes (`live`) would do for "1 selected" and "Deleted Ida Lund" as well.
- `Toast` goes away with its element. Today one with an `action` stays for 8 seconds on the next page, where its button does nothing. That is why undo stands in a line here, which is not said aloud.
- When the row with the focus is deleted, the focus falls to the start of the page. Wanted: the next row of the `Table` takes it.
- Two `index(…)` in one `#[table(…)]` that share a column make clippy warn about a "duplicated attribute". It is a false alarm, and with `allow_attributes` denied a plugin cannot answer it.
- `Hotkey` with `escape` does nothing while a field has the focus, so a form cannot be left by a key while typing. Wanted: `global` for keys of a plugin, as for `mod+enter`, or the first `escape` leaves the field.
- `useLocale()` for dates, instead of finding the language through a text.
- Fields in a `Row` shrink with it. Today two fields side by side are cut off on a phone unless each is put into a `Stack` of its own.
- `Table` on a phone: the second line of a cell stays when the cell has an avatar.
- A list that loads its next rows while scrolling, as an alternative to pages.
- Lossless reading and writing of vCard in the SDK, beside `acloud::collections`. This plugin has its own in `src/vcard/`; a mail plugin will need the same.
- `index` on an expression or on `jsonb`, for search over 10,000 rows without reading each.

## 9. The account name of the caller

A phone asks for `/remote.php/dav/addressbooks/users/{user}/`. The plugin has to know whether `{user}` is the person who signed in, and writes the name into the addresses it answers. `me()` gives id and name, not the account. Wanted: `me()?.account`, as `lead/calendar-storage` uses it already. A list of accounts for other people is not needed here: the address of a shared book ends in the id of its owner, so it stays when an account is renamed.

Also needed for step 4: `/remote.php/dav/addressbooks` and `/.well-known/carddav` free to claim.

## Things

For the one way of working together that comes with a later pair (`agents/GO.md`, news of 2026-12-23, 12:00). No bridges to single apps are built here until then.

**Kinds of things this app has**

| Kind | A card shows |
| --- | --- |
| Contact | Photo or initials, name, job and company, first mail address and first phone number, labels |
| Label | Name, how many contacts carry it; it stands for all of them when a mail, an event or a file is given to it |
| Address book | Name, colour, how many contacts, whose it is and with whom it is shared |

Who may not read one of them sees "No access", the same as for a thing that does not exist.

**Buttons this app puts on things of others**

- On a person or a bare mail address (sender of a mail, guest of an event, member of a chat): "Save as contact", or "Open contact" when the address is known already.
- On a vCard file (mail attachment, Drive): "Import contacts".
- On a mail: "Save everyone in this mail".

**What this app wants from others, on a contact**

- "Write a mail", "Start a chat", "Call", "Plan a meeting" on the person, and the first of these on a label and on several chosen contacts.

**Slots the pages offer**

| Slot | About | Where | Size |
| --- | --- | --- | --- |
| `contact.actions` | one contact | under the name, beside Email, Call and Map | buttons in one line |
| `contact.activity` | one contact with all its mail addresses and numbers | below the notes, where the recent mails stand now | full width of the page, up to 5 rows and a link "all" per app |
| `contact.facts` | one contact | below "About" | lines of name and value |
| `selection.actions` | up to 5000 chosen contacts | menu of the selection | menu entries |
| `label.actions` | one label | menu of the label | menu entries |

`contact.activity` would replace the recent mails and meetings this app reads itself today through `src/mailbox.rs` and `src/meetings.rs`; mails, meetings, shared files and open tasks with a person belong in the same place.
