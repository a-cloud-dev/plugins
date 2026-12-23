# What PDF needs from the platform

What costs people most comes first. Nothing here is worked around in the plugin.

| | What is missing | What a person notices today | Wished interface |
| --- | --- | --- | --- |
| 1 | The tick "Allow changes" in the file picker is off, also when the plugin asks for writing | A PDF opens read only. To highlight something one has to go back, choose the file again and see the small tick below the list | `<FilePicker write="needed">`: the button says "Open and allow changes", a second one "Only read". Or a way to ask for the right to write later, for a file already open: `files::ask_write(file)`. An editor of any kind needs this |
| 1a | **A fault:** choosing a file again without the tick takes the right to write away (`capabilities/drive/consent.rs`: `can_write = excluded.can_write`) | Whoever takes an open PDF once more, to compare or to combine it, finds it read only afterwards | choosing may add rights, never remove them: `can_write = given.can_write OR excluded.can_write`; taking away stays under "Files in apps" |
| 2 | A page that belongs to one `Surface` | 224 px of side bar, a second title line and an empty strip below the pages; about a third of the window at 1440 × 900 | announced: `<Page fill>`, `height="fill"` |
| 3 | An address opened out of a surface | A link in a PDF shows its address with "Copy address" instead of opening after a click | `surface.open(address)`: the page asks or opens a new tab. Also asked for by chat |
| 4 | A file saved to the computer out of a surface | An export goes to Files only; from there it takes the menu and "Download" | `surface.download(name, blob)`, as `upload(name, blob)` takes it. The file is made in the surface and is none of its `files`, so naming one of them is not enough |
| 5 | Opening a PDF from Files, and "New from this file" | One opens the app first, then the file | announced; the route `/edit/{file}` is ready |
| 6 | Name, sharing and versions of the open file | The name in the head line cannot be changed, there is no button Share | announced; one place each is kept in `surface/pdf/Title.tsx` |
| 7 | More files from Files for the open page | It works through a second visit of the page, one file at a time | `<Surface>` with `surface.choose({ accept, several })`, answering with files the page handed over |
| 8 | The focus of a surface | The arrow keys scroll only after a first click into the page | announced: `<Surface autoFocus>` |
| 9 | `acloud-plugin dev` does not see files that were renamed or that replace a file by a move | The old version keeps running until the command is started again | watch the folder, not the single files |
| 10 | Two built files with one name | `surface/editor.tsx` and `surface/assets/editor.js` clash in the package. The message is clear; `check` and `build` could say it before `dev` does | assets in a folder of their own |

## Things

| Kind | A card shows |
| --- | --- |
| PDF file | name, folder, last change with person, number of pages, first page as a small picture, "signed" when it carries a signature |
| Comment in a PDF | the marked words, the text, person and time, name of the file and page; a click opens the file at that place |

A card of something the reader may not open says "No access", the same as for something that does not exist.

**Buttons on things of others**

- a PDF anywhere (attachment of a mail, file in a chat, file of an issue): Open in PDF, Fill and sign;
- several PDF files or pictures in Files: Combine into one PDF;
- a document, spreadsheet, page of a wiki, mail: Save as PDF, as soon as its app hands one over.

**Slots other apps may fill**

| Name | About | Where | How large |
| --- | --- | --- | --- |
| `pdf.file.side` | the open file | the pane on the right, one more button in the rail | 300 px wide, full height; on a phone a sheet of at most 60 % |
| `pdf.file.head` | the open file | head line, left of Search | one button |
| `pdf.selection` | the open file and the chosen words | the small bar at chosen text, after Copy | one button |
