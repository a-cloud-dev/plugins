# Page elements Projects still needs

Screens so far: frame, directory, board, issue panel and issue page. Each entry names the screen, the native source and the smallest general addition. Ordered by how much of the original look or function it blocks.

| # | Screen | Native source | Missing element or property | What the page does now |
| --- | --- | --- | --- | --- |
| 1 | Issue: description, comments | `src/features/ui/IssueComments.tsx`, `IssueExtras.tsx` | `RichText {label,value,editable,mentions?,issues?}` with change/submit: formatted text, `/` commands, `@` people, `#` issues | Plain multiline field. Formatted text can be read, not edited |
| 2 | Issue: files | `src/features/ui/IssueExtras.tsx` | `FilePicker {label,open}` with `choose{id}`, and an address that opens a file in Files | Files are listed and removed, none can be attached or opened |
| 3 | Issue: fields | `src/features/ui/IssueFields.tsx` | `TextField.commit` event on Enter and blur (inline edit) | A Save button appears after a change |
| 4 | Issue: fields | `IssueFields.tsx` | `DateField {label,value}` | Text field `YYYY-MM-DD` |
| 5 | Issue: fields | `IssueFields.tsx`, `Glyphs.tsx` | `Select.options[].marks` (status dot, avatar, priority icon) and search in options | Text options; assignee limited to 20 people |
| 6 | Issue: fields | `IssueFields.tsx` | `Properties` rows with the label beside the value; `MultiSelectField` | Stacked fields; checkboxes for components and versions |
| 7 | Issue: head | `src/features/ui/IssuePanel.tsx` | `Menu {label,items}` and a way to copy a plugin address | Icon buttons; no "copy link" |
| 8 | Board toolbar | `src/features/ui/QuickFilters.tsx`, `Board.tsx` | `SearchField`, `ToggleChip`, compact `Select` without a visible label, a spacer in `Row` | Text field, checkboxes, labelled select on several lines |
| 9 | Directory | `src/features/ui/DirectoryView.tsx` | `ListItem.actions [{icon,label,pressed}]`, `Switch` | Star shown as a mark and set on the project header; checkbox |
| 10 | Directory, lists | `DirectoryView.tsx`, `IssuePanel.tsx` | `Empty {icon,title,body}` with a button | One line of text |
| 11 | Issue: links, work log, files | `IssueExtras.tsx`, `IssueWorklog.tsx` | `ListItem.actions` | Rows with an icon button |
| 12 | Frame | `src/features/ui/CommandMenu.tsx`, `Frame.tsx` | `CommandPicker {open,items}` for the `.` key; `Hotkey` for `Escape` and `.` menus | Only `c`, `g p`, `j`, `k` |
| 13 | Create issue | `src/features/ui/CreateIssueDialog.tsx` | A short confirmation after a visit ("KEY created"), autofocus | The dialog closes without a word |
| 14 | Create project | `src/features/ui/ProjectDialog.tsx` | `TextField.hint`, cancel in the `Dialog` footer | A line of text under the field |
| 15 | Comments | `IssueComments.tsx` | Icons `edit` and `link` | A text button |
| 16 | Backlog | `src/features/ui/Backlog.tsx`, `BacklogRow.tsx` | `List.id` and `ListItem.id` with a `move {item,list,index}`: rows dragged and ordered within and between lists | The sprint of an issue is set in its panel; issues cannot be ordered |
| 17 | Backlog, releases, settings | `Backlog.tsx`, `SettingsParts.tsx` | `Section.framed` with marks and buttons in its header | The title and facts stand above, the button in a row of its own |
