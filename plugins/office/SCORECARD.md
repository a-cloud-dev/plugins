# Score card of Office

Yardstick: Microsoft Word, Excel and PowerPoint, the real products, as their public help describes them. State of 2026-12-23. There was no Microsoft account and no installed copy: nothing was tried or timed there, and a verdict on their side is an estimate from the documentation.

State of the suite: **documents can be used**; spreadsheets and presentations are not offered yet, so the start page does not show them. PDF waits for word.

## 1. Arrangement

As in `agents/office-layout.md`. A command that does nothing is left out, not shown.

### Common frame

| Part | State |
| --- | --- |
| Head line: name, state, undo, redo, command search `Alt+Q`, Comments | stands |
| Head line: click the name to rename, Share | missing, CORE-REQUESTS 4 |
| Ribbon with File first, tabs, groups with names and lines, corner button, big and small buttons, split buttons | stands |
| Double click on a tab and `Ctrl+F1` fold the ribbon | stands |
| A group that does not fit becomes one button with its content below | stands, from right to left; Word shrinks in several steps |
| Tabs for the selection at the right, own colour | stands: table, picture, shape, header and footer |
| Mini bar at a selection, and above the menu of the right click | stands |
| `Alt` shows key tips | stands; the letters are taken from the words, not those of Word |
| File opens a full page: New, Open, Info, Save a copy, Print, Export | stands; Options missing |
| Panes right (search, comments, changes, spelling), navigation left | stands; the pane for styles and for the format of a picture are missing |
| Phone: document first, ribbon as a sheet from below | stands |

### Documents

| Tab | Groups that stand | Missing |
| --- | --- | --- |
| Home | Clipboard, Font, Paragraph, Styles, Editing | Paste as text only from the button (CORE-REQUESTS 6) |
| Insert | Pages, Tables, Illustrations, Links, Comments, Header and footer, Text, Symbols | Media |
| Draw | | the whole tab, shown when drawing works |
| Design | Document formatting, Page background | |
| Layout | Page setup, Paragraph, Arrange | |
| References | Table of contents, Footnotes, Citations, Captions, Index | Research |
| Mailings | | the whole tab |
| Review | Proofing, Language, Comments, Tracking, Changes | Speech, Accessibility, Compare, Protect |
| View | Views, Show, Zoom | Window |
| Table design, Table layout, Picture, Shape, Header and footer | stand | |
| Work area | grey, ruler above, status bar with page, words, language, zoom | ruler at the left, buttons for the views in the status bar |

### Spreadsheets, presentations

Not begun.

Pictures of the three sizes, light and dark, empty selection, table and picture chosen: `pictures/`.

## 2. Daily and weekly functions, documents

*Equal* means: the same steps, tried in the browser or covered by a test. The runs drive the real surface in Chromium with a real file and read the saved file back.

| Weight | Function of Word | Ours | Proof, or what is missing |
| --- | --- | --- | --- |
| 3 | New document, from a template | equal | run "cloud", `a_new_file_opens_in_the_chosen_folder` |
| 3 | Type, delete, select, move with keys and mouse | equal | runs "type", "use"; `typed_text_is_there_after_saving_and_opening_again`, `a_double_press_takes_the_word_and_typing_replaces_only_that` |
| 3 | Saves itself | equal | run "cloud", `saving_keeps_the_new_content_and_its_version` |
| 3 | Bold, italic, underline, size, font, colour, highlight | equal | runs "type", "use" |
| 3 | Styles | equal | gallery and list, run "type" |
| 3 | Lists, alignment, distances, indents | equal | runs "type" and "ruler": the three markers by mouse and arrow keys, the file holds the new indents |
| 3 | Undo, redo | equal | runs |
| 3 | Search and replace | equal | run "text": count, whole word, case, next, previous, one, all with the number replaced |
| 3 | Tables: insert by grid, rows, columns, merge, styles, borders | equal | runs "table": every step read back from the saved file; deleting cells asks as Word does, but cannot move the rest up |
| 3 | Pictures: insert, resize, wrap | equal | run "picture": insert, drag a corner, exact size, wrap, move, style, turn, alt text, crop, delete, undo; cropping is a window with numbers, Word also lets the edges be dragged |
| 3 | Comments, answer, resolve | equal | run "text": write, answer, resolve, delete, read back from the saved file |
| 3 | Print | equal | runs "cloud" and "print": `Ctrl+P` and File, Print open the print window of the browser with the pages as drawn. The text on them is a picture, exporting a PDF keeps it as text |
| 3 | Work in one document at the same time | **worse** | the largest gap; a second writer keeps a copy: `a_file_changed_by_someone_else_is_never_overwritten` |
| 3 | Lines break as in Word with Calibri and Cambria | **worse** | other fonts are taken, CORE-REQUESTS 5 |
| 2 | Track changes, accept, reject | equal | run "use" |
| 2 | Spelling | equal | run "use"; which languages have a dictionary is not measured yet |
| 2 | Header, footer, page number | equal | run "references": placeholder in the language of the person, different first page, close, page number |
| 2 | Table of contents, footnotes, captions | equal | run "references"; `a_press_leads_from_a_footnote_back_to_the_text` |
| 2 | Export as PDF, OpenDocument, web page, Markdown, text | equal | run "export": all six written, PDF, OpenDocument, rich text and web page opened again in LibreOffice with all words, table and picture; `an_export_lies_beside_and_is_not_a_recent_file` |
| 1 | Export with nothing lost | **worse** | rich text loses the footer, Markdown names a picture that does not come with it |
| 2 | Find a command by its name | equal | `a command is found by its own words, …` |
| 2 | Compare two documents | missing | |
| 1 | Mail merge | missing | |

## 3. Fidelity

- A part of the file the engine does not know survives saving: `a_part_the_engine_does_not_know_survives_saving`.
- A damaged file gives a message with a reason: `damaged_files_are_refused_with_a_reason`.
- Dark: text and lines are lifted to 4.5 to 1 on the page and on filled cells, the file keeps its colours: `every_colour_can_be_read_on_a_dark_page_and_on_a_filled_cell`. View, White page switches it off.
- Not measured yet: a set of publicly licensed files, opened, saved and compared part by part.

## 4. Measured

Headless Chromium in a container with 4 shared cores, own server on the same machine, generated document of 240 pages.

| | At most | Measured |
| --- | --- | --- |
| Key to drawn, begin and end of 240 pages | 30 ms | median 23 and 25 ms; one in ten takes longer than 26 and 33 ms, so **not always inside at the end of the text** |
| Scrolling | 60 a second | median 16.7 ms, 95th 19.7 ms a frame |
| First page, engine not kept, 20 Mbit/s | 3 s | not measured |
| First page, engine kept | 0.5 s | not measured |

## 5. Clicks and keys

Not counted yet.

## 6. Worst lines, next

Spreadsheets and presentations; two people at once; the phone, where a whole page at 43 % cannot be read.
