# Requests to the core

## The ribbon

The element `Ribbon` of SDK 0.76.0 was compared with our own, `surface/ui/Ribbon.tsx`, which stays for now. What the element would need so that an editor with a drawn surface can take it:

- a menu or gallery whose entries the surface draws itself: pictures of transitions, equations, charts and cell styles made from the open file;
- the same data for a command search inside the editor;
- an answer to `onPreview` without a way through the page for each entry under the pointer, or a measured time for it;
- a control for a field of our own: the gallery of styles in the real look of the document, the format list of cells.

## What is missing, and what we wish for

Here with SDK 0.91.0 and in use: the page for one surface, the keyboard at the start, opening from Files, new files, the live channel of a file, `FileBar`, `Page search`, `open`, the icons of the three types, `Page unsaved`, a closed window that leaves its room at once.

| | What | Why | Wished interface |
| --- | --- | --- | --- |
| 3 | Entries in the launcher | Documents, spreadsheets and presentations are three apps for the reader | announced |
| 6 | Reading the clipboard | The button Paste can only ask for `Ctrl+V`: the sealed frame may not read the clipboard | `surface.clipboard.read()` after a click |
| 9 | A template of `[[creates]]` per language | The first sheet of a new workbook is called Sheet1 for a German reader too | `template = { en = "blank.xlsx", de = "blank-de.xlsx" }` |
| 11 | Where a file lies | The start page shall show the folder of a recent file; `files::Entry` does not say it, and what we keep ourselves is wrong after the first move | `Entry.folder: Option<{ id, name }>`, empty when the person may not see the folder |
| 8 | Labels of a surface in the language of the person without passing them | The language comes with our data today | `surface.language` |
| 13 | A word when `rename` or `versions` of the bar is done | The cloud does both itself and tells the page nothing: the old name and the old text stay. We ask for name and version every 5 s while the keyboard is elsewhere, and when it comes back | `onCloud(action)` of `FileBar` after the window closes, or an event for a renamed file |
| 14 | Opening the search from a surface | Word opens it with `Alt+Q`; the keys of a surface end in the surface, `Ctrl+K` is Insert link there. A small window of our own answers `Alt+Q` until then | `surface.search()`, or `keys` of `search` in `FileBar` |
| 15 | More than 300 commands, and words they are also found by | The spreadsheet has 802 entries, so long lists such as the functions are left out of the bar; ours also finds a command by its name in the other language | `commands` up to 1,000 with an optional `also` that is searched, not shown |
| 16 | Undo in one tap on a phone | At 375 px undo and redo go into the menu of the bar: two taps for the most used button of an editor | one action of `start` marked to stay |
| 18 | A join that failed | `liveRooms.enter` drops a refused `join` without a word, the window then stays alone. We ask again after 5 s without an answer | `surface.live.join` rejects, or the shell tries again |
| 19 | One's own member in a live room | `onSnapshot` does not say which member of the roster one is; we write a name of our own into the presence | `member` in `LiveSnapshot` |
| 20 | One line per browser instead of one per tab for live rooms | Every open file keeps its own `/watch/` stream, in the background too. Over plain HTTP/1.1 a browser allows six: with five files of one person open, the sixth tab and every other page of the cloud wait without end (measured on `4e3818f9`: tab 1 to 5 load in 0.2 s, tab 6 not within 7 s). With HTTP/2 it does not show | the way of `news.ts`: one tab holds the stream and passes it on, or one stream that carries several rooms |
| 21 | Large files of a plugin packed as well as Brotli can | `word.wasm` goes over the line with 4.73 MB; with quality 11 it would be 4.18 MB, 0.22 s less at 20 Mbit/s for the first page. It takes 36 s once. On the way to the frame a.cloud also loads the chunk `RichText` (127 KB) and two more cuts of Inter (137 KB) that Office does not use: 0.1 s | quality 11 for files above 1 MB when the package is built or taken in, or a `.br` next to the file in the package that the cloud serves as it is; `RichText` only where a page shows it |
| 22 | Keep the keys typed while a frame is exchanged | When a page takes over a new edition, the old frame goes and the new one gets the keys only 0.21 s later (measured twice in a real a.cloud, 73,950 to 74,160 ms and 82,319 to 82,496 ms). What is typed in between goes to the page and is lost: with a word every 0.7 s one word in some of the changes. Office keeps every key from the moment its own script runs, before that only the shell can. Wanted: the shell holds the plain keys of that moment and gives them to the new frame. | open |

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
