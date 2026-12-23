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

Here with SDK 0.65.3 and in use: the page for one surface, the keyboard at the start, opening from Files, new files, `FileActions`, `open`.

| | What | Why | Wished interface |
| --- | --- | --- | --- |
| 3 | Entries in the launcher | Documents, spreadsheets and presentations are three apps for the reader | announced |
| 4 | Share in one click | `FileActions` draws a button that opens a menu; from the head line of an editor Share is four clicks away | a call `visit`-like of the page, `fileAction(node, 'share')`, that opens the window of the cloud right away |
| 5 | The shared fonts of the cloud | A document written with Calibri or Cambria is measured with other widths and breaks its lines elsewhere | a list of families and their files for a surface; `addFont` of the engine takes them |
| 6 | Reading the clipboard | The button Paste can only ask for `Ctrl+V`: the sealed frame may not read the clipboard | `surface.clipboard.read()` after a click |
| 7 | The live channel for a file | Two people in one document; today a second writer keeps a copy | announced |
| 9 | A template of `[[creates]]` per language | The first sheet of a new workbook is called Sheet1 for a German reader too | `template = { en = "blank.xlsx", de = "blank-de.xlsx" }` |
| 11 | Where a file lies | The start page shall show the folder of a recent file; `files::Entry` does not say it, and what we keep ourselves is wrong after the first move | `Entry.folder: Option<{ id, name }>`, empty when the person may not see the folder |
| 10 | Forms in a surface | The frame of a surface has no `allow-forms`: every `<form>` in it is silently dead, only the console says so. We use a small element of our own now | `acloud-plugin check` names a `<form>` in a surface, or the frame gets `allow-forms` |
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
