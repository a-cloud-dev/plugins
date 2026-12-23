# Requests to the core

What the platform cannot do yet and this plugin needs, most costly first. Nothing of it is worked around. State: SDK 1dc74ef, a.cloud 6496f3cd.

## 1. A link to a mail address and a phone number on any element

- **What:** `ListItem`, `Tag`, `Table` cells and `Property` take only paths of the plugin.
- **What a person notices:** in the list, the mail address and the number are plain text. A contact has to be opened before a mail can be written or a number dialled. On the page of a contact the links are there, through read-only `RichText`, which looks a little different from the values beside them.
- **Also:** `sms:` is refused in rich text ("This text cannot be shown"), so a message to a mobile number cannot be started.
- **Wanted:** `to="mailto:…"`, `to="tel:…"`, `to="sms:…"` and `to="https://…"` on `ListItem`, `Property` and cells of `Table`, opened by the shell. One more step later: `mailto:` opens the mail plugin when it is there.

## 2. Pictures on `Avatar`, and sizes

- **What:** `Avatar` takes a name, no file, and has one size of 20 pixels.
- **What a person notices:** lists show letters, never the face, even where a contact has a photo.
- **Wanted:** `<Avatar name file={id} size="small | medium | large" />`, and `file` on the avatar of a `Table` cell.

## 3. Row actions only under the pointer

- **What:** `actions` of `Table` are drawn in every row at all times.
- **What a person notices:** three buttons in each of a hundred rows, where Google Contacts shows them only for the row under the pointer.
- **Wanted:** row actions appear on hover, focus and for the current row, and always on touch. Best as the usual behaviour of `Table` and `ListItem`, with pressed ones (a star that is set) always visible.

## 4. Copy a value

- **What:** the action `copy` of `Menu` copies only a link into the plugin.
- **What a person notices:** a number or an address has to be marked by hand.
- **Wanted:** `<CopyButton label value />`, or `copy: string` on `Property`, `ListItem` and items of `Menu`.

## 5. Undo in the message itself

- **What:** a toast has a text and no action.
- **What a person notices:** after "Contact deleted" the way back is the button `Undo` in the head line and the key `z`, and not the message the eye is on.
- **Wanted:** `toast(text, { action: { label, onPress } })`.

## 6. Buttons at the right edge of the head line

- **What:** `AppHeader` puts its children right behind the title. The server accepts a `Spacer` there, the test kit refuses it ("Spacer is not allowed here"), because `Spacer` belongs in a `Row`.
- **What a person notices:** nothing any more: this plugin puts its buttons into the first line of the page instead. That costs one line, and Save scrolls away on a long form (`mod+enter` still saves).
- **Wanted:** `AppHeader` with `actions`, or `Spacer` allowed in it.

## 7. The version of an entry without reading it

- **What:** `Batch::replace`, `remove` and `move_to` take an `Object`, which only the platform can make since 1dc74ef. The plugin therefore reads every contact again before it changes it. `collections::Version::new(key, etag)` is announced.
- **What a person notices:** changing a hundred contacts at once takes longer than it needs to.
- **Wanted:** what is announced.

## 8. Share an address book with everyone

- **What:** `Grantee::Everyone` exists, but `collections::grant` refuses it for calendars and address books.
- **What a person notices:** an address book for the whole house needs a group with everybody in it.
- **Wanted:** `collections::grant(id, &Grantee::Everyone, role)`.

## 9. Open a mail in the mail plugin

- **What:** `acloud::mail` gives the conversations with a person, and no address under which the mail plugin shows one.
- **What a person notices:** the recent mails on the page of a contact can be read as a line and not opened; in Google Contacts one click opens them.
- **Wanted:** `thread.path`, or an exported `mail::open(thread) -> path`. The same for "write to these people": a way into the mail plugin that takes hundreds of recipients, which a `mailto:` link cannot hold.
- **Seen besides:** whoever has no mailbox and whoever did not allow it look the same to a plugin (`NotFound`, `Denied`), so the page can only name both.

## 10. More of the directory

- **What:** `acloud::directory` gives a name for a person, and no mail address, phone number, title or photo.
- **What a person notices:** colleagues cannot be opened or saved as contacts from the directory.
- **Wanted:** the fields a person allows others to see, and a search over them.

## 11. Counts in the navigation

- **What:** `NavItem` has no count.
- **What a person notices:** how many contacts a label has is visible only after opening it.
- **Wanted:** `count?: number` on `NavItem`, quiet, at the right edge.

## 12. Print

- **What:** no element starts printing. The script of a `Surface` can, but only for what it draws itself.
- **What a person notices:** printing takes the browser's own command, which prints the navigation too.
- **Wanted:** `<PrintButton label />` and a style sheet for paper that leaves the navigation and the buttons out.

## 13. Small ones

- **Fault:** a sequence loses against a single key with the same last letter. With `c` and `g c` on one page, `g` then `c` runs `c`; with `s` and `g s` it starred a contact instead of opening a page. `useHotkeyDispatcher` takes the first match of the list; a waiting sequence should win. Until then this app uses last letters that stand for nothing alone.
- Two `index(…)` in one `#[table(…)]` that share a column make clippy warn about a "duplicated attribute". It is a false alarm, and with `allow_attributes` denied a plugin cannot answer it.
- `Hotkey` with `escape` does nothing while a field has the focus, so a form cannot be left by a key while typing. Wanted: `global` for keys of a plugin, as for `mod+enter`, or the first `escape` leaves the field.
- Focus a `SearchField` or `NameField` by a key: a `ref` or `focus` prop. Today the field is made anew with `autoFocus`, which loses the cursor.
- `useLocale()` for dates, instead of finding the language through a text.
- `Table` drops its columns one after the other as the room gets less, the last ones first. Today they all go at once on a phone, and on a tablet of 768 pixels the actions at the end of a row are reached only by scrolling sideways.
- Fields in a `Row` shrink with it. Today two fields side by side are cut off on a phone unless each is put into a `Stack` of its own.
- `Table` on a phone: the second line of a cell stays when the cell has an avatar.
- A list that loads its next rows while scrolling, as an alternative to pages.
- Lossless reading and writing of vCard in the SDK, beside `acloud::collections`. This plugin has its own in `src/vcard/`; a mail plugin will need the same.
- `index` on an expression or on `jsonb`, for search over 10,000 rows without reading each.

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

`contact.activity` would replace the recent mails this app reads itself today through `src/mailbox.rs`: next meetings, shared files and open tasks with a person belong in the same place.
