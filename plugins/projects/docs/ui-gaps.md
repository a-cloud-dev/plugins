# Page elements Projects still needs

Each entry names the screen, the native source and the smallest general addition. Ordered by how much of the original look or function it blocks.

| # | Screen | Native source | Missing element or property | What the page does now |
| --- | --- | --- | --- | --- |
| 1 | Issue: description, comments | `src/features/ui/IssueComments.tsx`, `IssueExtras.tsx` | `RichText {label,value,editable,mentions?,issues?}` with change/submit: formatted text, `/` commands, `@` people, `#` issues | Plain multiline field. Formatted text can be read, not edited |
| 2 | Backlog | `src/features/ui/Backlog.tsx`, `BacklogRow.tsx` | `List.id` and `ListItem.id` with a `move {item,list,index}`: rows dragged and ordered within and between lists | The sprint of an issue is set in its panel; issues cannot be ordered |
| 3 | Frame | `src/features/ui/CommandMenu.tsx`, `Frame.tsx` | `CommandPicker {open,items}` for the `.` key; `Hotkey` for `Escape` | Only `c`, `g p`, `j`, `k` |
| 4 | Issue: summary | `IssuePanel.tsx` | `TextField.size="large"` without a visible label: a heading edited in place | A labelled field |
| 5 | Backlog, releases, settings | `Backlog.tsx`, `SettingsParts.tsx` | `Section.framed` with marks and buttons in its header | The title and facts stand above, the button in a row of its own |
| 6 | Issue: files | `IssueExtras.tsx` | `ListItem.node`: a row that opens a file in Files | A `FileLink` and a button in a row |
