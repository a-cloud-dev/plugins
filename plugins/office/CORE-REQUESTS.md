# Requests to the core

## The ribbon

The element `Ribbon` of SDK 0.76.0 was compared with our own, `surface/ui/Ribbon.tsx`, which stays for now. What the element would need so that an editor with a drawn surface can take it:

- a menu or gallery whose entries the surface draws itself: pictures of transitions, equations, charts and cell styles made from the open file;
- the same data for a command search inside the editor;
- an answer to `onPreview` without a way through the page for each entry under the pointer, or a measured time for it;
- a control for a field of our own: the gallery of styles in the real look of the document, the format list of cells.

## What is missing, and what we wish for

Here with SDK 0.86.0 and in use: the page for one surface, the keyboard at the start, opening from Files, new files, the live channel of a file, `FileBar`, `Page search`, `open`.

| | What | Why | Wished interface |
| --- | --- | --- | --- |
| 3 | Entries in the launcher | Documents, spreadsheets and presentations are three apps for the reader | announced |
| 5 | The shared fonts of the cloud | A document written with Calibri or Cambria is measured with other widths and breaks its lines elsewhere | a list of families and their files for a surface; `addFont` of the engine takes them |
| 6 | Reading the clipboard | The button Paste can only ask for `Ctrl+V`: the sealed frame may not read the clipboard | `surface.clipboard.read()` after a click |
| 9 | A template of `[[creates]]` per language | The first sheet of a new workbook is called Sheet1 for a German reader too | `template = { en = "blank.xlsx", de = "blank-de.xlsx" }` |
| 11 | Where a file lies | The start page shall show the folder of a recent file; `files::Entry` does not say it, and what we keep ourselves is wrong after the first move | `Entry.folder: Option<{ id, name }>`, empty when the person may not see the folder |
| 8 | Labels of a surface in the language of the person without passing them | The language comes with our data today | `surface.language` |
| 13 | A word when `rename` or `versions` of the bar is done | The cloud does both itself and tells the page nothing: the old name and the old text stay. We ask for name and version every 5 s while the keyboard is elsewhere, and when it comes back | `onCloud(action)` of `FileBar` after the window closes, or an event for a renamed file |
| 14 | Opening the search from a surface | Word opens it with `Alt+Q`; the keys of a surface end in the surface, `Ctrl+K` is Insert link there. A small window of our own answers `Alt+Q` until then | `surface.search()`, or `keys` of `search` in `FileBar` |
| 15 | More than 300 commands, and words they are also found by | The spreadsheet has 802 entries, so long lists such as the functions are left out of the bar; ours also finds a command by its name in the other language | `commands` up to 1,000 with an optional `also` that is searched, not shown |
| 16 | Undo in one tap on a phone | At 375 px undo and redo go into the menu of the bar: two taps for the most used button of an editor | one action of `start` marked to stay |
| 17 | Leaving a live room when the window is closed | Closing a tab or loading another page leaves the member in the room for 34 s (measured); the others still see that face, and if that window was the one that saves, the file waits so long | the shell sends `leave` on `pagehide`, or the server lets a member go with its stream |
| 18 | A join that failed | `liveRooms.enter` drops a refused `join` without a word, the window then stays alone. We ask again after 5 s without an answer | `surface.live.join` rejects, or the shell tries again |
| 19 | One's own member in a live room | `onSnapshot` does not say which member of the roster one is; we write a name of our own into the presence | `member` in `LiveSnapshot` |
| 20 | The icon of a type in a list and in the navigation | The owner's drawings for documents, spreadsheets and presentations shall stand wherever a type is shown. `FileBar` takes `{ asset }`; `NavItem`, `NavAction`, `Menu` and the marks of `ListItem` take only names of icons, so the recent files show a coloured letter and the navigation a general sign | `{ asset: 'docs.svg' }` wherever `icon` stands, or as a mark of its own |

## Things

What the app adds to the way apps work together.

| Kind | A card shows |
| --- | --- |
| Document | name, folder, last change with person, number of pages, first page as a small picture |
| Spreadsheet | name, folder, last change with person, names of the sheets |
| Presentation | name, folder, last change with person, number of slides, first slide as a small picture |

A card of a file the reader may not open says "No access", nothing else, the same as for a file that does not exist.

**Buttons on things of others**

- file in one of our formats: Edit; in a folder: New document, New spreadsheet, New presentation;
- page of a wiki, note, mail: Continue as a document;
- list of issues, table: Open as a spreadsheet;
- event: Take minutes, a new document named after the event with date and people.

**Slots other apps may fill**

| Name | About | Where | How large |
| --- | --- | --- | --- |
| `office.document.side` | the open file | a pane on the right, beside comments and styles | 300 px wide, full height; on a phone a sheet of at most 60 % |
| `office.document.head` | the open file | head line, left of Comments | one button |
| `office.insert` | the open file and the place of the cursor | tab Insert, a group of its own | up to three buttons; the answer is text, a picture or a table |
| `office.start` | the person | start page, below the last files | full width, at most 240 px high |
