# Requests to the core

## The ribbon

The ribbon is described as data in `surface/ui/ribbon.ts` and `surface/word/tabs/`, and drawn by `surface/ui/Ribbon.tsx` until the element arrives. What the element has to do so that the three apps can use it:

- tabs, among them a first button that opens a page instead of a tab, and tabs that come and go with the selection, in a colour of their own;
- groups with a name below and a small button for the dialog; blocks inside a group: one big button, a stack of three small ones with words, rows of icons, a field of our own;
- buttons, switches, menus, buttons with a main action and a menu; menu entries that draw themselves (a grid for tables, colours, symbols);
- a group that no longer fits becomes one button with the same content below it;
- a command is one record with id, parameters, words, icon, "is on"; one function answers whether it is off and which keys it has;
- the command search and the key tips read the same data;
- on a phone the ribbon stands at the bottom and opens as a sheet.

## What is missing, and what we wish for

| | What | Why | Wished interface |
| --- | --- | --- | --- |
| 1 | A page that belongs to one `Surface` entirely | The editor is an app window. The navigation of the shell takes width, and a page without `Nav` leaves an empty column | `<Page fill>`: no title, no padding, the shell folded to its icons |
| 2 | The frame of a surface may take the focus when the page opens | After opening a document the first letters go nowhere until the person clicks into it | the page passes the focus on after a navigation the person started, `Surface autoFocus` |
| 3 | Opening from Files, and entries in the launcher | Documents, spreadsheets and presentations are three apps for the reader | announced |
| 4 | Rename, versions, sharing, download from inside the app | The name in the head line should be a field, the second button on the right is Share | announced; one place each is kept in `surface/ui/Frame.tsx` and `surface/ui/Backstage.tsx` |
| 5 | The shared fonts of the cloud | A document written with Calibri or Cambria is measured with other widths and breaks its lines elsewhere | a list of families and their files for a surface; `addFont` of the engine takes them |
| 6 | Reading the clipboard | The button Paste can only ask for `Ctrl+V`: the sealed frame may not read the clipboard | `surface.clipboard.read()` after a click |
| 7 | The live channel for a file | Two people in one document; today a second writer keeps a copy | announced |
| 8 | Labels of a surface in the language of the person without passing them | The language comes with our data today | `surface.language` |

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
