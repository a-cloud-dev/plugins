# What PDF needs from the platform

What costs people most comes first. Nothing here is worked around in the plugin. Numbers that are missing were answered, up to SDK `711f257`, and are in use: any number of saves in an hour, choosing a file again keeps the right to write, the whole page, links, download of the open file and of what was made here, the question "Open and allow changes", folders with a new one in My files, opening from Files, the keyboard at the start.

| | What is missing | What a person notices today | Wished interface |
| --- | --- | --- | --- |
| 1 | A `FilePicker` that was closed opens again only after the next click of the person (`remote/host/files.tsx`: `sequence() <= dismissed`) | When a folder is refused, the page wants to ask again at once, and nothing came. We give each question a `FilePicker` with a `key` of its own | `open` that went from false to true opens it, whoever caused it |
| 2 | A surface cannot fill the screen: its frame has no `allowfullscreen` | Ctrl+L or F11 for one page on the whole screen, as Acrobat has it. The reading view hides everything of ours, the bar of a.cloud stays | `allow="fullscreen"` on the frame, or `surface.fullscreen(true)` right after a click |
| 3 | A notification cannot be about a file of Files, only about a kind of ours, a calendar or an address book | Comments cannot name a person who then hears of it (`@Pia`), as Acrobat does in shared files. A thing of our own would show names of files to people who may not open them | `Notification::new("mentioned", Node, path)`: only who may open the file hears of it, and the link opens the file in the app |
| 7 | More files from Files for the open page | It works through a second visit of the page, one file at a time | `<Surface>` with `surface.choose({ accept, several })`, answering with files the page handed over |
| 9 | `acloud-plugin dev` does not see files that were renamed or that replace a file by a move | The old version keeps running until the command is started again | watch the folder, not the single files |
| 10 | Two built files with one name | `surface/editor.tsx` and `surface/assets/editor.js` clash in the package. The message is clear; `check` and `build` could say it before `dev` does | assets in a folder of their own |
| 12 | The text of a PDF may hold the sign U+0000, and PostgreSQL refuses it: `crates/core/src/search/extract.rs:106` fails with "invalid byte sequence for encoding UTF8: 0x00" | Such a file is never found by its words, and the server log says "search job failed" | take U+0000 out of the text before it goes to `search_extract_cache` |
| 14 | An update of the app renews the open page also while somebody is typing. `remote/host/session.ts:294` keeps the old session only when `unsavedIn(tree)` holds, and that (`host/kept.ts`) looks at `DockWindow` alone, not at `Page unsaved` | Somebody types a note, the administrator updates PDF: the note is empty afterwards, although the head line said "Not saved yet" and the page had set `unsaved` | `unsavedIn` also asks `Page unsaved`; the page is renewed as soon as that is false again. **Mended in `core-fix/unsaved`, waits to be joined** |
| 15 | The first Ctrl+K of a visit opens the search after about 340 ms, the next ones after 30 ms (same in Files) | What is typed in between goes to the page: in a PDF the letters S, U, D choose tools | load the search when the browser has time, right after the page is shown. **Mended in `core-fix/search-ready`, waits to be joined**; the pause of React was the larger part |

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
