# Requests to the core

What the platform cannot do yet and this plugin needs, most costly first. Nothing of it is worked around. State: SDK 711f257, a.cloud 4e3818f9.

Delivered with this pair and in use here: links to mail addresses, numbers and web pages on cells, `Property` and `ListItem`, pictures and sizes of `Avatar`, `copy`, `count` on `NavItem`, `collections::Version::new`; since the correction release also counts of any size, a large `Avatar` beside a text, and sequences like `g s` beside `s`. An action on `Toast` is there too; the undo stays in its own line, for the reason in number 8.

Number 4 (an address book for everyone) is done in this app since the books are its own. The account name of the caller and the paths for phones came with this pair. Numbers 1 to 3 (row actions under the pointer, buttons in the head, short messages) are delivered with 0.76.0, buttons that lead to `mailto:`, `tel:` and `sms:` with 0.77.0, all in use here; the others keep their numbers.

## 5. Mails and meetings on the page of a contact

- **What:** two apps that call each other are refused ("bindings form a cycle", `crates/runtime/src/generation.rs`), also when both are optional. Mail and Calendar call Contacts for suggestions, so Contacts calls neither. The recent mails and the meetings with a person therefore need the slot `contact.activity` (below), filled by Mail and by Calendar.
- **What a person notices:** the page of a contact shows neither; in Google Contacts they are one click away.
- **Also wanted:** a way into the mail app that takes hundreds of recipients, which a `mailto:` link cannot hold.

## 6. More of the directory

- **What:** `acloud::directory` finds a person by name or by a confirmed address, and gives the name and the account. It gives no mail address, phone number, title or photo.
- **What a person notices:** colleagues cannot be opened or saved as contacts from the directory.
- **Wanted:** the fields a person allows others to see, and a search over them.

## 7. Print

Done in the plugin: a `Surface` draws the contacts and `surface.print()` prints them. Nothing is wanted.

## 8. Small ones

In `core-fix/spoken`, for the pair after 0.93.1: the title that is said, the toast that goes with its element, the focus after a deleted row.

- On a phone the new round button lies over the arrow to the next page of a `Table` until the page is scrolled to its end. Wanted: the row with the pages keeps clear of it.
- `to` on an action of a `Table` row, as cells have it: a `mailto:` or `tel:` link. On a phone the columns are hidden, and "Call" in the menu of a row cannot be offered.
- A text over the limit of an element stops the whole page ("Table: Invalid length: Expected <=200"). One long value written by a phone was enough to close the list for everybody who shares the address book. Mended here by shortening each value; wanted: the kit cuts a text of a mark or a cell by itself.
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
- Lossless reading and writing of vCard in the SDK. This plugin has its own in `src/vcard/`; a mail plugin will need the same.
- `index` on an expression or on `jsonb`, for search over 10,000 rows without reading each.

## 9. Found on the way out of the core

- **An app that no longer starts stops every other installation.** *Delivered with 0.92.0 and tried on 4e3818f9 with the same old calendar: Contacts is installed and runs with its 49,800 contacts, the administration says "Does not run until it is updated. Its data is kept." One wish is left: whoever opens the old app reads "Something went wrong. Please try again."; trying again does not help, so the page should say that the app needs an update. 0.93.1 says so by its log; not tried with this app.* On a test server with a calendar app built for the pair before, a.cloud efc3b144 refused to install Contacts: "acloud:platform/scheduling@1.0.0: the platform does not offer this interface". The message does not name the app it is about, and the same error is in the log every 30 seconds. Wanted: the old app is set aside with its name and the reason, the others go on.
- **A large answer of `serve` has to be kept.** `Response::blob` with a blob that was just stored gives 502, unless the app calls `keep()`, and then the app has to remember and release it itself (`src/dav/large.rs`, table `reply`). Wanted: the server sends a blob made in this request and lets it go afterwards, or the guide says that it does not.

## 10. The home page asks no app for its day

*Delivered with 0.93.1 and tried: the birthday of today stands under "Today" and leads to the contact.*

- **What:** `#[agenda]` is in the SDK and in `shell.wit`, and this app answers it, but no code of the server calls it since "remove the built-in apps from the core" (4d12a29e). `app.agenda(..)` in a test works, so an app cannot see that nobody asks.
- **What a person notices:** the birthday of today is not on the home page. For Calendar and Tasks it is the same with meetings and tasks of today.
- **Wanted:** the home page shows the entries of all installed apps, or the function leaves the SDK.

## 11. Back on a phone never leads out of an app

*Delivered with 0.93.1 and tried at 375 px.*

- **What:** at 375 px, list, contact, back, back: the contact is there again, and so on for ever. A contact opened from the home page leads back to the list, not to the home page.
- **Why:** for what is open the platform adds an entry to the history, back tells the app, the app visits its list, and that is a new entry.

## 12. An update of the app takes the cursor away from whoever writes

*Delivered with 0.93.1 and tried: 251 words typed through an update, all there.*

- **What:** the app is updated while somebody writes. In the form of a new contact the cursor jumps to the first name and the rest of a note lands there; on the page of a contact the rest is taken as shortcuts.
- **Why:** the platform renews the page unless it says `unsaved`. This app keeps every draft and does not want to ask before leaving, so it never says it.

## 13. Speed: what the core does for one opening

Numbers of 2026-12-25 on 335dd949, the list of Contacts with 20,120 contacts, tables in SCORECARD "Speed with much data".

- **60 of 71 queries are the core's.** The 11 of the app take 2 ms together, the answer takes 63.
- **Before every query of an app the core asks two of its own** (`SELECT EXISTS (..)` over the rights, `SELECT s.schema_name, s.authority ..`). In the log of the database 3 to 8 ms lie between two small queries of the app, which themselves take 0.1 to 0.2. Eleven queries make most of the 63 ms. Wanted: ask once for one request.
- **`only: ['notifications']` is fetched twice at every full load,** within 40 ms, 16 ms and 18 queries each. The app is not asked for it.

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
| `contact.activity` | one contact with all its mail addresses and numbers | below the notes | full width of the page, up to 5 rows and a link "all" per app |
| `contact.facts` | one contact | below "About" | lines of name and value |
| `selection.actions` | up to 5000 chosen contacts | menu of the selection | menu entries |
| `label.actions` | one label | menu of the label | menu entries |

`contact.activity`: mails, meetings, shared files and open tasks with a person belong in the same place.
