# What PDF needs from the platform

What costs people most comes first. Nothing here is worked around in the plugin. Numbers that are missing were answered by SDK `d71ddcb` and are in use: the whole page, links, download of the open file, opening from Files, the keyboard at the start.

| | What is missing | What a person notices today | Wished interface |
| --- | --- | --- | --- |
| 0 | **A fault that stops saving:** what a surface uploads counts for an hour as "waits to be used", also after `files::autosave` or `files::create` took it, and `blobs::release` changes nothing on an upload that was never kept (`plugin_apply`: only `is_kept = false`). At most 40 files or 256 MiB may wait (`capabilities/uploads.rs:13`) | After 40 saves in an hour every further one is refused with 413 "too many files wait to be used". Any editor that saves by itself gets there within minutes; a file of 20 MB after 12 saves. Until then PDF saves less often from the 16th save of an hour on, and at once with Ctrl+S or when the tab is left; an export makes 30 pictures at most | what a request took over with `autosave`, `replace` or `create` is dropped from `plugin_blobs` with that request; `release` deletes the row of an upload that is not kept |
| 1 | The tick "Allow changes" in the file picker is off, also when the plugin asks for writing | A PDF opens read only. To highlight something one has to go back, choose the file again and see the small tick below the list | `<FilePicker write="needed">`: the button says "Open and allow changes", a second one "Only read". Or a way to ask for the right to write later, for a file already open: `files::ask_write(file)`. An editor of any kind needs this |
| 1a | **A fault:** choosing a file again without the tick takes the right to write away (`capabilities/drive/consent.rs`: `can_write = excluded.can_write`) | Whoever takes an open PDF once more, to compare or to combine it, finds it read only afterwards | taken for the next version: choosing may add rights, never remove them: `can_write = given.can_write OR excluded.can_write`; taking away stays under "Files in apps" |
| 1b | The picker for a folder is empty until one types, and "My files" itself is not in it. Someone without a folder finds nothing at all | Export, redacted copy and "Keep my version as a copy" end in an empty window; one has to know the name of a folder or make one in Files first (seen with server `9628b4f1`, `ui/FileNodePicker.tsx`) | without words: the folder of the open file, then the last used and the top ones, "My files" among them, and "New folder"; the tick "Also allow changes" set for a folder one saves into |
| 4 | A file saved to the computer out of a surface | An export goes to Files only; from there it takes the menu and "Download" | `surface.download(name, blob)`: taken for the next version |
| 6 | Name, sharing and versions of the open file | The name in the head line cannot be changed, there is no button Share | announced; one place each is kept in `surface/pdf/Title.tsx` |
| 7 | More files from Files for the open page | It works through a second visit of the page, one file at a time | `<Surface>` with `surface.choose({ accept, several })`, answering with files the page handed over |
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
