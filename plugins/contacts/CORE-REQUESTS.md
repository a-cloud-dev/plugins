# Requests to the core

What the platform cannot do yet and this plugin needs, most costly first. Nothing of it is worked around. State: SDK 25bc533, a.cloud 49d1ecae.

## 1. Surfaces are not packaged

- **What:** `acloud-plugin build` of 25bc533 leaves `assets/photo.js` out and does not ask for `acloud:surface`. The server then refuses the plugin: "names at most 8 surfaces, each with a script in assets/". Known, and being fixed.
- **What a person notices:** the plugin cannot be installed with that tool. With the fixed tool, a photo can be chosen, dropped or pasted and cropped.
- **Checked with:** a local copy of the command line tool that packages `assets/*.js`. It is not in this repository. The plugin itself is written for the documented interface and needs no change.

## 2. A link to a mail address and a phone number on any element

- **What:** `ListItem`, `Tag`, `Table` cells and `Property` take only paths of the plugin.
- **What a person notices:** in the list, the mail address and the number are plain text. A contact has to be opened before a mail can be written or a number dialled. On the page of a contact the links are there, through read-only `RichText`, which looks a little different from the values beside them.
- **Wanted:** `to="mailto:…"`, `to="tel:…"` and `to="https://…"` on `ListItem`, `Property` and cells of `Table`, opened by the shell. One more step later: `mailto:` opens the mail plugin when it is there.

## 3. Copy a value

- **What:** the action `copy` of `Menu` copies only a link into the plugin.
- **What a person notices:** a number or an address has to be marked by hand.
- **Wanted:** `<CopyButton label value />`, or `copy: string` on `Property`, `ListItem` and items of `Menu`.

## 4. Pictures on `Avatar`, and sizes

- **What:** `Avatar` takes a name, no file, and has one size of 20 pixels.
- **What a person notices:** lists show letters, never the face, even where a contact has a photo.
- **Wanted:** `<Avatar name file={id} size="small | medium | large" />`, and `file` on the avatar of a `Table` cell.

## 5. Undo in the message itself

- **What:** a toast has a text and no action.
- **What a person notices:** after "Contact deleted" the way back is the button `Undo` in the head line and the key `z`, and not the message the eye is on.
- **Wanted:** `toast(text, { action: { label, onPress } })`.

## 6. Mail for contacts nobody saved

- **What:** no plugin can see who mail was exchanged with, and when.
- **What a person notices:** "Other contacts", "Frequently contacted" and the last interactions of Google Contacts are missing.
- **Wanted:** from the mail plugin or the platform: `correspondents(since, limit) -> [{address, name, count, last}]` and `messages_with(address, limit) -> [{subject, at, link}]`, each only for the person signed in and only when they allow it.

## 7. More of the directory

- **What:** `acloud::directory` gives a name for a person, and no mail address, phone number, title or photo.
- **What a person notices:** colleagues cannot be opened or saved as contacts from the directory.
- **Wanted:** the fields a person allows others to see, and a search over them.

## 8. Counts in the navigation

- **What:** `NavItem` has no count.
- **What a person notices:** how many contacts a label has is visible only after opening it.
- **Wanted:** `count?: number` on `NavItem`, quiet, at the right edge.

## 9. Print

- **What:** no element starts printing. The script of a `Surface` can, but only for what it draws itself.
- **What a person notices:** printing takes the browser's own command, which prints the navigation too.
- **Wanted:** `<PrintButton label />` and a style sheet for paper that leaves the navigation and the buttons out.

## 10. Small ones

- Focus a `SearchField` or `NameField` by a key: a `ref` or `focus` prop. Today the field is made anew with `autoFocus`, which loses the cursor.
- `useLocale()` for dates, instead of finding the language through a text.
- `Table` drops its columns one after the other as the room gets less, the last ones first. Today they all go at once on a phone, and on a tablet of 768 pixels the actions at the end of a row are reached only by scrolling sideways.
- Fields in a `Row` shrink with it. Today two fields side by side are cut off on a phone unless each is put into a `Stack` of its own.
- `Table` on a phone: the second line of a cell stays when the cell has an avatar.
- A list that loads its next rows while scrolling, as an alternative to pages.
- Lossless reading and writing of vCard in the SDK, beside `acloud::collections`. This plugin has its own in `src/vcard/`; a mail plugin will need the same.
- `index` on an expression or on `jsonb`, for search over 10,000 rows without reading each.
