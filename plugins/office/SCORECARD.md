# Score card of Office

Yardstick: Microsoft Word, Excel and PowerPoint, the real products, as their public help describes them. State of 2026-12-23. There was no Microsoft account and no installed copy: nothing was tried or timed there, and a verdict on their side is an estimate from the documentation.

State of the suite: **documents, spreadsheets and presentations can be used**. PDF waits for word.

## 1. Arrangement

As in `agents/office-layout.md`. A command that does nothing is left out, not shown.

### Common frame

| Part | State |
| --- | --- |
| Head line: name, state, undo, redo, command search, Comments | stands, as the one bar of a.cloud (`FileBar`, pictures `bar-*`): no bar and no field of our own above the ribbon. The search finds 300 commands, text in this file and everything else; `Alt+Q` opens a small window that finds every command. Undo needs two taps on a phone, CORE-REQUESTS 16. Tests `undo, a command and a search from the bar reach the document`, `the bar shows the state of the file and sends its presses to the editor`; walked in a real a.cloud |
| Head line: click the name to rename, Share | Share is one click, rename, earlier versions and download are two. A new name shows within 5 s, a version brought back is read again by itself; so is a file someone else changed, as long as nothing here would be lost: `a file changed elsewhere is read again only when nothing would be lost` |
| Files: a click opens the file here, "New" offers document, workbook and presentation | stands |
| Start page: blank files and 24 templates as pictures of their first page, recent files with the mark of their kind and the time in words, pins | stands; the folder of a recent file is missing (CORE-REQUESTS 11) |
| Links: `Ctrl` and click, right click, in cells also the card at the cell | stands, also to places inside the file |
| Ribbon with File first, tabs, groups with names and lines, corner button, big and small buttons, split buttons | stands |
| Double click on a tab and `Ctrl+F1` fold the ribbon | stands |
| A group that does not fit becomes one button with its content below | stands, from right to left, first without labels, then as one button; no tab is cut off at 1440, 1280 and 1024 (run "over") |
| Tabs for the selection at the right, own colour | stands: table, picture, shape, header and footer |
| Mini bar at a selection, and above the menu of the right click | stands |
| `Alt` shows key tips | stands; the letters are taken from the words, not those of Word |
| File opens a full page: New, Open, Info, Save a copy, Print, Export | stands; Options holds AutoCorrect in Word and PowerPoint, kept for each person (`options_are_kept_for_each_person_and_program`, `suite/options.test.ts`); Info in Word inspects the document before it is handed on (`what_the_inspection_removes_comes_back_with_undo`) |
| Panes right (search, comments, changes, spelling), navigation left | stands, with the pane for styles in Word (pictures `styles-*`): every style in its real look, apply, change with colour and spacing, match to the selection, gallery, own ones new and deleted; `a_changed_style_keeps_its_new_look_in_the_file`, `a_style_of_ones_own_can_be_renamed_and_deleted`; the pane for the format of a picture is missing |
| Phone: document first, ribbon as a sheet from below | stands; a document flows in reading size at the width of the screen, the page view is one tap away in the status bar. A picture or table wider than the screen is moved sideways |
| A file that would lose something when saved | stands: a bar names what and how much before anything is written, with a copy as the first choice |

### Documents

| Tab | Groups that stand | Missing |
| --- | --- | --- |
| Home | Clipboard, Font, Paragraph, Styles, Editing | Paste as text only from the button (CORE-REQUESTS 6) |
| Insert | Pages, Tables, Illustrations, Links, Comments, Header and footer, Text, Symbols | Media |
| Draw | Tools (select, lasso, eraser), pens with colour and width, ink to shape, hide ink | ink to text |
| Design | Document formatting, Page background | |
| Layout | Page setup, Paragraph, Arrange | |
| References | Table of contents, Footnotes, Citations, Captions, Index | Research |
| Mailings | Create (envelopes, labels), Start, Write and insert fields, Preview results, Finish | sending as mail; fields with a grey ground |
| Review | Proofing, Speech, Accessibility, Language, Comments, Tracking, Changes, Protect | Compare: the engine reads the second document only from a path of the computer |
| View | Views, Show, Zoom | Window |
| Table design, Table layout, Picture, Shape, Header and footer | stand | |
| Work area | grey, rulers above and at the left with margins and tab stops to pull, status bar with page, words, language, page or flowing view, zoom | – |

### Spreadsheets

| Tab | Groups that stand | Missing |
| --- | --- | --- |
| Home | Clipboard, Font, Alignment, Number, Styles, Cells, Editing | |
| Insert | Tables, Illustrations, Charts, Sparklines, Filters, Links, Comments, Text, Symbols | stands; icons are one sheet for all three apps, equations from LaTeX with a preview (`an_equation_is_laid_out_and_survives_the_file`) |
| Page Layout | Themes, Page setup, Scale to fit, Sheet options, Arrange | names of the themes are English |
| Formulas | Function library, Defined names, Formula auditing, Calculation, with watch window | |
| Data | Get data, Queries, Sort and filter, Data tools, Forecast, Outline | sources other than text and tables |
| Review | Proofing, Accessibility, Comments, Protect | stands |
| View | Workbook views with the page layout (pictures `pagelayout-*`: real sheets of paper with margins, header and footer to click, one empty page ahead; `page_layout_keeps_every_cell_between_the_margins_of_a_page`, browser test "a header is written on the page itself"; 37 to 41 ms for an entry in 20,000 rows), Show, Zoom, Window | rulers and repeated titles in the page layout; split is left out, the engine shows it only as frozen panes |
| Chart, Table, Picture, Shape, Slicer, PivotTable | stand when chosen | |
| Work area | name box, cancel, accept, fx, formula bar that can be pulled larger, frame in green, fill handle, widths by drag and double click, sheet tabs with plus at the left, average, count and sum, buttons for the three views, zoom | - |

### Presentations

| Tab | Groups that stand | Missing |
| --- | --- | --- |
| Home | Clipboard, Slides, Font, Paragraph, Drawing, Editing | |
| Insert | Slides, Tables, Images, Illustrations, Links, Comments, Text, Symbols, Media | screen recording, online pictures and videos |
| Draw | Tools, pens, eraser | ink to shape |
| Design | Themes, Variants, Customise with slide size and background | |
| Transitions | Preview, Transition, Timing | sound |
| Animations | Preview, Animation, Advanced, Timing | |
| Slide Show | Start, Set up, Monitors | rehearsing times, recording |
| Review | Spelling, Word count, Accessibility, Comments, Protect | compare |
| View | Presentation views, Master views, Show, Zoom | Window |
| Shape, Picture, Table, Diagram, Chart, Playback, Slide master | stand when chosen | |
| Work area | slides with numbers at the left, on the phone below; notes; panes for format, selection, animations, comments, search; buttons for the views and zoom in the status bar; ruler, grid, guides | |

Every window was opened once and confirmed by Enter and by click, 140 in all: it closes, or it says in words what is missing. Pictures at 768 of all three apps, empty and full, and of loading, a damaged file and one that could not be loaded.

Quotation marks follow the language of the text in Word and of the person on slides: `quotes_follow_the_language_of_the_text`, `quotes_follow_the_language_of_the_person_when_the_text_names_none`. Enter right after a word goes to the first hit in all three apps.

Pictures of the three sizes, light and dark, empty selection, table, picture and chart chosen, and the bar that names a loss, mailings, drawing, options, the inspection, an equation and the start page: `pictures/`.

## 2. Daily and weekly functions, documents

*Equal* means: the same steps, tried in the browser or covered by a test. The runs drive the real surface in Chromium with a real file and read the saved file back.

| Weight | Function of Word | Ours | Proof, or what is missing |
| --- | --- | --- | --- |
| 3 | New document, from a template | equal | run "cloud", `a_new_file_opens_in_the_chosen_folder` |
| 3 | Type, delete, select, move with keys and mouse | equal | runs "type", "use"; `typed_text_is_there_after_saving_and_opening_again`, `a_double_press_takes_the_word_and_typing_replaces_only_that` |
| 3 | Saves itself | equal | runs "cloud" and "many saves": 42 saves in 45 seconds, all taken; `Ctrl+S` right after a key writes that key too, in a cell it takes the entry first; `saving_keeps_the_new_content_and_its_version` |
| 3 | Bold, italic, underline, size, font, colour, highlight | equal | runs "type", "use" |
| 3 | Styles | equal | gallery and list, run "type" |
| 3 | Lists, alignment, distances, indents | equal | runs "type" and "ruler": the three markers by mouse and arrow keys, the file holds the new indents |
| 3 | Undo, redo | equal | runs |
| 3 | Search and replace | equal | run "text": count, whole word, case, next, previous, one, all with the number replaced |
| 3 | Tables: insert by grid, rows, columns, merge, styles, borders | equal | runs "table": every step read back from the saved file; deleting cells asks as Word does and moves the rest left or up, for every selected cell, and says why when merged cells are in the way (`kit/office/word/tests/cells.rs`, `tests/browser/cells.mjs`, pictures `cells-*`) |
| 3 | Pictures: insert, resize, wrap | equal | run "picture": insert, drag a corner, exact size, wrap, move, style, turn, alt text, crop, delete, undo; cropped by pulling the edges as in Word, on a phone too, a second time from where it stood: `a picture in a document is cropped by its edges, …`, pictures `crop-*`; only a turned picture is cropped by numbers |
| 3 | Comments, answer, resolve | equal | run "text": write, answer, resolve, delete, read back from the saved file |
| 3 | Print | equal | runs "cloud" and "print": `Ctrl+P` and File, Print open the print window of the browser with the pages as drawn. The text on them is a picture, exporting a PDF keeps it as text |
| 3 | Work in one document at the same time | equal | letters of others appear while they write, with their mark and name; undo takes back only one's own: `whatever_three_people_do_at_once_ends_in_one_document`, `undo_takes_back_only_what_i_did`, `comments_notes_and_lists_made_at_once_stay_two`, browser test `two people write in one document…`; walked with two windows in a real a.cloud, bringing back a version too. Two who type at once without a pause lose no letter: `two who type at the same time without a pause lose no letter`, `a step that comes while another is taken in is not passed over`. **A window closed in the middle of a word**, the other typing on, saved file read back: 1 and 3 of 107 and 128 letters are lost, those of the last third of a second; with a line of 600 ms delay 13 of 114; what the other wrote was whole each time. If the closed window was the one that saves, another takes over after 15 s, until then the words are in the room. Only `.docx`; `.rtf`, `.odt` and the like keep a copy as before. When Office is updated, open windows save, renew themselves in a pause and come back at the same place (own list 43). The version list names who saved, not who wrote; a face stays up to 34 s after a window is closed (CORE-REQUESTS 17) |
| 3 | Lines break as in Word with Calibri, Cambria, Arial, Times New Roman and Courier New | equal | the freely licensed fonts made with the same widths (Carlito, Caladea, Liberation) come along unchanged and are fetched only when a file or a choice needs them, in all three apps; `words are as wide in the fonts of Word as they are there`, `words on a slide are as wide as in PowerPoint` (`tests/browser/twins.mjs`). Nine pages in each of four of them, 1,472 lines: not one breaks elsewhere than in LibreOffice with the same widths; not compared with Word itself. Before, 259 pages in Calibri were 287. Aptos and Georgia have no free twin and are still replaced by others |
| 2 | Track changes, accept, reject | equal | run "use" |
| 2 | Spelling | equal in English, German, French, Spanish, Portuguese, Dutch, Polish and Danish, **worse** in others such as Italian and Swedish | wrong words get a red wave on the page once they are left, a right click offers better ones, F7 walks through them, "Ignore all" and an own dictionary that is kept for the person and holds in all three programs. Every language of a document brings its own list when it is met (0.2 to 1.4 MB), a French passage in a German letter is checked in French: `letters_in_other_languages_are_right`, `slips_in_other_languages_find_their_word`, `french_in_a_german_letter_is_checked_in_french`, `tests/browser/abroad.mjs`, pictures `spelling-french-*`; tried on about 20,000 words each of the translated messages of TypeScript in French, Spanish, Polish and Brazilian Portuguese: 138 to 215 different words stood red, most of them English terms of programming; Danish and Dutch only on a letter. Lists of Italian and Swedish exist only under GPL or LGPL, there the checker of the browser helps. German is a list of our own of 763,000 words that takes compounds apart (`Lieferantenbewertung`), knows `dass` from `daß` and, in Swiss text, `Strasse`: `german_text_asks_for_the_list_and_gets_its_waves`, `slips_are_found_and_the_right_word_comes_first`, browser tests `german.mjs`, pictures `spelling-*`. Tried on 15,900 words of real German interface text: 144 different words stood red, nearly all of them English terms or real mistakes. It does not judge grammar, and no commas, as Word does. Text in other languages goes through the checker of the browser; headers and notes get waves too, F7 does not walk into them |
| 2 | Header, footer, page number | equal | run "references": placeholder in the language of the person, different first page, close, page number |
| 2 | Table of contents, footnotes, captions, cross-references | equal | run "references"; `the_list_of_figures_finds_german_captions`, `a_reference_finds_german_captions_and_says_where_they_stand`, pictures `cross-reference-*`; `a_press_leads_from_a_footnote_back_to_the_text` |
| 2 | Export as PDF, OpenDocument, web page, Markdown, text | equal | run "export": all six written, PDF, OpenDocument, rich text and web page opened again in LibreOffice with all words, table and picture; `an_export_lies_beside_and_is_not_a_recent_file` |
| 2 | Save a file or an export to the device | equal | from Export with two clicks, in the own format or any other; a file nobody changed comes byte for byte; when writing took too long for the browser one more click saves it: `saving.test.ts`, browser test "a changed document goes to the device as a PDF and in its own format", walked in a real cloud |
| 1 | Export with nothing lost | **worse**, a little | in rich text the words and pictures are all there, and since 0.5.1 also what a paragraph and its letters look like: indents, spacing, line height, tabs with leaders, shading, what stays together, small and all capitals, hidden words, width between letters, kinds of underline, taken from the style where the style gives them (before, the engine wrote none of it and this line did not say so): `a_paragraph_keeps_its_measures_in_the_rich_text`, `what_a_style_gives_goes_into_the_rich_text_and_comes_back`, `looks_of_letters_go_into_the_rich_text_and_come_back`, `every_sample_goes_through_the_rich_text_without_losing_a_word`. Still lost: borders around letters, text effects, fixed heights of table rows. Looked at in LibreOffice, not in the original. Charts, diagrams, grouped shapes and freehand drawings go in as pictures with a clear ground and can no longer be changed there; opened in LibreOffice they lie where they lay: `charts_groups_and_strokes_of_a_pen_go_into_the_rich_text_as_pictures`, `a_picture_beside_the_text_keeps_its_place_in_the_rich_text`. Opened in Office again a picture beside the text stands where it stood, turned, cut and with its description, also from files of other programs, and stars, lines and connectors are back: `a_picture_another_program_placed_is_read_where_it_stands`, `stars_lines_and_connectors_come_back_from_the_rich_text`, `tabs_shading_and_what_stays_together_are_read`. Text boxes with what lies in them, shapes (`text_boxes_and_shapes_go_into_the_rich_text_with_their_words`), headers, footers, page numbers, notes, links, pictures, tables, comments and lists: `a_footer_with_page_numbers_goes_into_the_rich_text`, `every_header_and_footer_comes_back_in_its_section`. Markdown carries its pictures in the file: `a_picture_comes_with_the_markdown_and_is_there_when_it_is_opened` |
| 2 | Find a command by its name | equal | `a command is found by its own words, …` |
| 2 | Compare two documents | missing | |
| 1 | Mail merge | equal without sending mail | run "mail": list from CSV or typed, address block, greeting, rules, preview, find, filter, errors, letters, labels, envelope; the made files read back. In the cloud the letters open as a file of their own. The list is not kept in the file and has to be chosen again after opening. Tests in `kit/office/word/tests/mail.rs`, `letters_of_a_mail_merge_get_a_name_of_their_own` |
| 1 | Draw with pen, highlighter, eraser, lasso | equal | run "review and draw": strokes counted in the saved file |
| 1 | Protect a document with a password | equal | run "review and draw": two different passwords refused, typing refused with a reason, protection read back from the file, wrong password refused |
| 1 | Accessibility checker | equal | run "review and draw": a picture without a description and a floating object are named, each with its remedy |
| 1 | Read aloud | equal, voice not heard | the sentence read is marked; the machine of the runs has no voice, the bar says so |

## 2b. Daily and weekly functions, spreadsheets

| Weight | Function of Excel | Ours | Proof, or what is missing |
| --- | --- | --- | --- |
| 3 | Type, correct, Enter and Tab as in Excel, also typed fast | equal | runs "basic" and "fast"; `enter_after_tabs_returns_to_the_first_column`, `enter_stays_inside_a_chosen_area` |
| 3 | Formulas, in German with German names and commas | equal | `formulas_change_language_and_come_back`, `every_function_name_has_one_translation`; suggestions, arguments and pointing at cells in run "basic" |
| 3 | Numbers, dates, money, percent | equal | `typed_values_are_read_the_german_way` |
| 3 | Copy, cut, paste, fill handle, move by dragging | equal | runs "basic" and "open lines"; `copied_german_numbers_come_back_as_numbers` |
| 3 | Rows and columns: insert, delete, hide, size | equal | runs "basic" and "open lines", sums follow |
| 3 | Undo, redo | equal | runs; `a_question_leaves_the_history_and_the_file_alone` |
| 3 | Sort and filter | equal | run "lists"; `a_filter_lists_every_value_of_its_column` |
| 3 | Tables with styles | equal | run "lists", pictures |
| 3 | Charts | equal | run "lists": insert and choose, read back from the saved file; columns, bars, lines, pie, ring, points, bubbles and net seen in a workbook made with Excel; titles of chart and axes are written where they stand, the type is changed from the ribbon and the right button: browser test `a chart takes its title where it stands and its type from the menu`, pictures `chart-*` |
| 3 | Saves itself, sums right after opening again | equal | `a_changed_number_reaches_every_sum_and_the_saved_file` |
| 3 | Print and PDF | equal | run "export"; `pages_are_printed_and_kept_as_pdf` |
| 3 | Work in one workbook at the same time | equal | cells of others appear when they are entered, their selection with a frame and name; a row put in by one moves what the other writes below; undo takes back only one's own: `whatever_three_people_do_at_once_ends_in_one_workbook` (24 random runs, every cell of the saved files compared), `a_row_put_in_by_one_moves_what_the_other_writes_below`, `sheets_charts_and_tables_made_at_once_stay_two`, browser test `two people work in one workbook…`; walked with five windows in a real a.cloud. 20,000 rows: a cell of another is taken in 8 ms, a row put in by another in 0.7 s (native build). Two rows put in at the same place at the same moment count once; a formula being typed does not follow a row put in meanwhile; sorting while another edits can lose his change |
| 2 | Conditional formatting | equal | run "lists"; `equal_cells_share_a_style_and_rules_get_their_own` |
| 2 | Data validation with list and refusal | equal | run "protect"; `a_checked_entry_is_held_back_until_it_fits` |
| 2 | PivotTable | equal | run "lists"; months and weekdays stand in the order of the calendar in German and English, up, down or as in the data, grouped dates name their months in German: five tests in `grid/tests/pivot.rs`; own menu on the right button; pictures `pivot-*` |
| 2 | Freeze, group, page breaks | equal | `grouped_rows_are_drawn_with_their_level`; page breaks are pulled in their preview, set ones drawn through and flowing ones dashed, a page pulled larger is printed smaller, a break pulled out is gone, the outer edge sets what is printed (`kit/office/grid/tests/breaks.rs`, `tests/browser/breaks.mjs`, pictures `breaks-*`); on a phone by the menu Breaks only |
| 2 | Protect a sheet, comments, trace formulas, next error | equal | runs "protect", "lists" |
| 2 | Text in a shape | equal | written in the shape, as in Excel |
| 2 | Spelling | equal in English, German, French, Spanish, Portuguese, Dutch, Polish and Danish, **worse** in others such as Italian and Swedish | F7 or Review names every wrong word with its cell and better ones; header and footer too, their codes left alone (`a_header_and_a_footer_are_checked_without_their_codes`); every text once, however many cells hold it, and a change reaches all of them in one step, text stays text, a heading of a table takes its formulas along: `slips_are_named_with_their_cell_and_mended_everywhere`, `grid/tests/proof.rs`, browser test `a sheet goes through its wrong words cell by cell`, pictures `sheet-spelling-*`. Notes and text boxes are gone through too; headers and footers are not, Excel does. A sheet does not say its language, so that of the person counts |
| 1 | Export as CSV | equal | semicolons, decimal commas and dates as the reader writes them, with the mark by which Excel knows the signs: `an_export_is_read_by_the_program_of_the_reader` |
| 2 | Open and change a CSV file | **better** | fields nobody touched stay sign by sign, where Excel turns `01067` into `1067`, `+49…` into a number, cuts long numbers and makes dates of `1.10`; separator, code page and line ends stay; German and English numbers are told apart by the file; columns open as wide as their content; another sheet never replaces the file: nine tests in `grid/tests/plain.rs`, browser test "one changed cell of a customer list…". A row with fewer fields gets the missing separators |

## 2c. Daily and weekly functions, presentations

| Weight | Function of PowerPoint | Ours | Proof, or what is missing |
| --- | --- | --- | --- |
| 3 | New presentation from a template, type into title and text | equal | runs "slides a"; `typed_text_lands_in_the_title_and_is_undone` |
| 3 | New, duplicate, move, delete, hide slides | equal | run "slides d": by menu, keys and dragging |
| 3 | Draw, move, size, turn, align and group shapes | equal | run "slides c"; `a_drawn_shape_is_selected_saved_and_read_again` |
| 3 | Pictures: insert, crop by the edges, styles, size | equal | run "slides a": cropped, one step back, ratio 1:1 |
| 3 | Tables: type in the first click, cells by dragging, merge, rows, columns, styles | equal | run "slides b"; `one_click_reaches_a_table_cell_and_dragging_picks_cells` |
| 3 | Charts with a data table | equal | run "slides e": data window and type; figures can be pasted from a spreadsheet |
| 3 | Show with F5, presenter view, all slides, pen, pointer, black | equal | run "show": a stroke of the pen is kept on its slide or thrown away; `the_show_runs_through_every_slide_to_its_end` |
| 3 | Undo, redo | equal | runs; what was typed in one go is one step, a correction made by itself a step of its own: `undo_by_key_takes_back_all_i_typed_and_nothing_of_the_other`, `several_commands_are_one_step_back` |
| 3 | Saves itself | equal | runs; clicking alone is no change: `choosing_a_shape_is_no_change_of_the_file` |
| 3 | Work in one presentation at the same time | equal | letters of others appear while they write, also in the same title; their shape has a frame, their caret a name, and a dot in the slide list shows who is where; undo takes back only one's own: `whatever_three_people_do_at_once_ends_in_one_presentation` (24 random runs of 50 commands, saved files compared, with files read again in between; 399 runs once by hand), `two_write_in_one_text_box`, `moving_a_shape_and_writing_in_it_go_together`, `grouping_does_not_lose_what_the_other_writes`, `a_shape_being_dragged_and_text_from_the_other_both_stay`, browser test `two people work in one presentation…`; walked with five windows in a real a.cloud, pictures `together-slides-*`. 384 slides: a letter costs the writer 2 ms and the others 2 ms (native build). A window closed in the middle of a word lost 3 and 12 letters, with 600 ms delay 26, the other writer none (four pairs of windows at once on one machine). Two who change the same diagram keep the later one; two equal shapes drawn on the same spot at the same moment count once |
| 2 | Themes, background, slide size, slide master | equal | runs "slides d" and "views" |
| 2 | Transitions and animations with a pane for their order | equal | run "slides a": both read back from the saved file |
| 2 | Notes | equal | run "slides a", read back from the saved file |
| 2 | Comments | equal | run "slides d"; `comments_carry_the_name_of_who_wrote_them` |
| 2 | Export as PDF, print | equal for the PDF | run "slides a"; handouts with 1, 2, 3 (with lines), 4, 6 or 9 slides on a page and notes pages as a PDF from File, Export (pictures `handouts-*`, test `handouts and notes pages go to the device as a PDF of their own`). Until 2026-12-24 this line called handouts built, yet only the engine had them, no button. `Ctrl+P` prints whole slides only: handouts are printed from their PDF |
| 2 | Video and sound in the show | equal | run "slides b": the video plays |
| 2 | Spelling | equal in English, German, French, Spanish, Portuguese, Dutch, Polish and Danish, **worse** in others such as Italian and Swedish | wrong words get a red wave on the slide, in tables and in turned shapes too, a right click offers better ones even where nothing is chosen, F7 goes through slides, tables and speaker notes: `a_slip_in_a_table_is_mended_and_found_at_the_caret`, `the_template_is_free_of_slips_and_a_slip_gets_a_wave`, browser test `a slide shows its mistakes, the menu and the pane mend them`, pictures `slide-spelling-*` |
| 1 | Rehearse times | equal | from the tab Slide show: a bar with next, pause, slide again, time of the slide and of the whole; at the end the times are kept as one step, stand under the slides in the sorter and drive the next show, one click removes them all; times already there do not turn the page while rehearsing: `a_rehearsal_waits_for_the_speaker_and_its_times_drive_the_next_show`, `pace.test.ts`, browser test `times are rehearsed…`, pictures `rehearse-*` |
| 1 | Record a show with voice and camera | missing | |
| 1 | Change upper and lower case without a selection | equal | the word at the caret is taken: `the_word_at_the_caret_changes_its_case_without_a_selection` |

## 3. Fidelity

259 files made by Microsoft Office, LibreOffice and others, from the test folders of openly licensed packages (python-docx, python-pptx, mammoth, odfpy, umya-spreadsheet, spreadsheet-ods, xlsx-populate, docx4js), opened, saved and compared part by part, element by element:

| | Opened | Written again | Content lost |
| --- | --- | --- | --- |
| Documents (docx, odt) | 84 of 84 | 84 | 2: a picture that is only a link to another place |
| Spreadsheets (xlsx, xlsm, ods) | 104 of 106; two ask for their password | 83; 21 ods can be read but not written | 4: pictures inside a group, two PivotTables, three of 89 formatting rules, a foreign macro |
| Presentations (pptx) | 69 of 69 | 69 | 1: a timing without an effect |

- Every one of the seven is noticed by the editor and named before the first save: `what_a_save_drops_is_named_and_counted`, run "loss". Word and Excel tell this only when the format is changed.
- What is not counted as content: identifiers of saving sessions, printer settings, small preview pictures, positions of windows. Colours of styles that point to the design are written as fixed colours in 12 of 84 documents: a later change of the design no longer reaches them.
- Effects and gradients of the design come back from the first file: `the_design_of_a_workbook_stays_whole`.
- A document with a password keeps it: `a_locked_document_stays_locked`. A workbook cannot be locked again; the bar says so first.
- 17 of the files lie in `kit/office/samples` with their sources and are opened, saved and compared in every test run.
- odp is no longer offered: the engine cannot read it. ods goes on as xlsx: `an_opendocument_workbook_is_read_and_goes_on_as_xlsx`.
- A part of the file the engine does not know survives saving: `a_part_the_engine_does_not_know_survives_saving`.
- A damaged file is refused with a reason (`damaged_files_are_refused_with_a_reason`) and the page says so in plain words. A file that could not be loaded is not called damaged and can be tried again: `a file that could not be loaded is not called damaged and loads the second time`.
- Dark: text and lines are lifted to 4.5 to 1 on the page and on filled cells, the file keeps its colours: `every_colour_can_be_read_on_a_dark_page_and_on_a_filled_cell`. View, White page switches it off.

## 4. Measured

Headless Chromium in a container with 4 shared cores, own server on the same machine, generated document of 240 pages. The line of 20 Mbit/s is a proxy that lets no more through, with 10 ms on the way.

| | At most | Measured |
| --- | --- | --- |
| Key to drawn, begin and end of 240 pages | 30 ms | median 23 and 24 to 26 ms, 90 of 100 below 27 and 28 to 31 ms; **3 to 20 of 120 keys at the end lie above 30 ms**. 11 of them are the layout inside the engine, which stays unchanged |
| Key to drawn at the begin of 240 pages while someone else types at the end | 30 ms | median 18.6 ms, 90 of 100 below 22.5 ms, **2 of 60 above 30 ms**, the longest 34 ms; alone in the room 18.4 ms, none above |
| Key to drawn in a long German document of 1700 paragraphs with 1700 wrong words, waves on | 30 ms | median 30.1 and 33.5 ms, longest 43 ms; with the check of spelling off 32.5 and 33 ms: the check costs nothing one can measure, the rest is the layout as above |
| Scrolling | 60 a second | median 16.7 ms, 95th 19.7 ms a frame |
| The same document open, engine kept | | 1.4 s |
| First page of a document, engine not kept, 20 Mbit/s, opened directly | 3 s | **3.3 to 3.5 s**, before 0.4.5 4.8 to 5.2 s. The engine comes in two parts now: 4.7 MB for opening, writing, undoing and saving, 4.5 MB follow once the page stands. 1.0 s are the page of a.cloud and our own scripts, 1.9 s the first part (CORE-REQUESTS 21). A command that is needed before the second part is there waits for it: `report-de.docx is shown and takes letters before the rest of the engine is there` |
| The same for a workbook | 3 s | 2.0 to 2.1 s, before 3.0 to 3.1 s; 1.9 MB, 3.1 MB follow |
| The same for a presentation | 3 s | 2.8 to 2.9 s; 4.1 MB, 3.5 MB follow |
| The same from the start page, after a few seconds there | 3 s | 0.6 to 0.8 s: the start page fetches the engine early, unless the device saves data |
| First page, engine kept | 0.5 s | **0.57 to 0.63 s** for documents, 0.47 to 0.56 s for workbooks, 0.49 to 0.54 s for presentations, 0.6 to 0.86 s the first time after the engine came; from the address to the page drawn, with the frame of a.cloud |
| Start page with 10,000 recent files, answer of the server | 100 ms | median 45 to 47 ms, longest 65 ms |

Spreadsheet of 20,000 rows and five columns with a sum over all of them, same machine:

| | At most | Measured |
| --- | --- | --- |
| Edit a cell to drawn | 50 ms | median 25 ms, 90 of 100 below 36; single outliers up to 250 ms on the shared machine |
| The same at the last row | 50 ms | median 26 ms, 90 of 100 below 29 |
| Scrolling | 60 a second | median 16.7 ms a frame |
| Open | | 1.0 to 1.2 s |

Three years of work in one file, generated, in the test page (`0.4.5` and `0.4.6`, engine kept):

| | Document, 80 chapters with tables, about 230 pages | Workbook, 20,000 rows, 60,000 formulas, five sums by name | Presentation, 160 slides |
| --- | --- | --- | --- |
| Open to drawn | 2.4 s, now 1.9 s: own words were taught after the first layout and made a second one | 1.9 s, now 1.9 to 2.0 s; 1.4 s are the reading in the engine | 0.9 s, now 0.5 s |
| Keys wait right after opening, because the file is checked for losses | 0.4 s, now not at all: the check has a worker of its own and gives its memory back | 1.6 s, now not at all | 0.2 s, now not at all |
| Select everything | the page stood 0.45 s, now less than 0.05 s: only marks in sight are drawn | less than 0.04 s | less than 0.04 s |
| Everything in bold | 0.5 to 0.8 s, one new layout of all pages in the engine | less than 0.04 s | less than 0.04 s |
| Search | less than 0.04 s | 0.10 to 0.14 s | less than 0.04 s |
| Save, keys wait meanwhile | 0.1 s | **0.4 to 0.5 s**, the writer of the engine, 1.5 s after the last change | less than 0.04 s |

Speed with much data (0.5.4, real a.cloud 0.93.1 with debug server and PostgreSQL on the same machine, 10,300 recent files of one person, median and slowest of 20 openings, everything the browser keeps is kept). Queries are what the database heard, without the steady work of the server in the background; nearly all are those of a.cloud, Office itself asks one for the list and one for the folder, in the editor two for options and own words:

| Page | Width | Answer of the server | Shown | Sent | Calls | Queries |
| --- | --- | --- | --- | --- | --- | --- |
| Start, all files | 1440 | 69, 89 ms | 0.48, 0.61 s | 15 KB | 53 | 93 |
| Start, documents | 1440 | 71, 100 ms | 0.52, 0.61 s | 15 KB | 54 | 88 |
| Document, 230 pages | 1440 | 50, 57 ms | 2.30, 2.43 s | 169 KB | 61 | 150 |
| Workbook, 20,000 rows | 1440 | 47, 57 ms | 1.77, 1.97 s | 1063 KB | 54 | 76 |
| Presentation, 160 slides | 1440 | 46, 54 ms | 0.83, 0.90 s | 241 KB | 58 | 216 |
| Start, all files | 375 | 50, 54 ms | 0.37, 0.45 s | 15 KB | 53 | 89 |
| Start, documents | 375 | 48, 55 ms | 0.34, 0.39 s | 15 KB | 52 | 91 |
| Document, 230 pages | 375 | 58, 77 ms | 2.19, 2.45 s | 170 KB | 60 | 202 |
| Workbook, 20,000 rows | 375 | 51, 61 ms | 1.58, 1.94 s | 1063 KB | 54 | 104 |
| Presentation, 160 slides | 375 | 48, 53 ms | 0.73, 0.80 s | 241 KB | 58 | 219 |

The search over all 10,300 files answers in 41 to 49 ms, four measured; 9 ms of it are the database.

Licences: the module for slides carried Ubuntu Light as its font of last resort. It draws with Inter there now; `licences.py` fails on any font, list, table, template or picture that lies in a module or in the app without a named source.

### Screen reader and keyboard

axe-core 4.14.1, 2026-12-24, German, light and dark: every tab, all 143 menus of the ribbon, six or seven panes and windows of each app at 1440 px, the start of each app at 375 px, in the real cloud the start page and an open document. Before: tabs of the ribbon, galleries and menus were announced wrongly. Now nothing is left but

- four cell styles (Calculation, Accent 2, 4 and 6) shown with the colours the file gets, 2.3 to 3.1 to 1; darker ones would show something else than the cell;
- the page around an open file has no heading of its own (CORE-REQUESTS 12).

Kept so by `tests/browser/menus.mjs`: every menu holds only what a menu may hold, every button has a name; the arrow keys walk through colours and galleries as they stand. Not yet: a walk by ear with a real screen reader.

## 5. Clicks and keys

Ours counted in the browser from an open document with the Home tab in front, run "count"; each result was read back, sorting only counted. The column of the original is counted from the public help, not tried.

| Task | Ours | Original |
| --- | --- | --- |
| Bold on a chosen word | 1 key or 1 click | the same |
| Heading 1 | 1 click, `Ctrl+Alt+1` | the same |
| Table of three by four | 3 clicks | the same |
| Picture from the device | 2 clicks and the file | 3 clicks and the file |
| Search a word | `Ctrl+F` and the word | the same |
| Run a command by its name | `Alt+Q`, a few letters, Enter | the same |
| Letters to a list from a file: list, address, greeting, finish | 9 clicks and the file, the letters are saved | 10 clicks and the file, then saving the letters |
| Sum under a column | `Alt+=`, Enter | the same |
| Sort a table by a column | 2 clicks | the same |
| Chart of an area | 3 clicks | the same |
| New slide | 1 click | the same |
| Start the show | `F5` | the same |
| Save | 0, after every pause | 0 in OneDrive, `Ctrl+S` elsewhere |
| Share from the open file | 4 clicks (CORE-REQUESTS 4) | 2 clicks, **better there** |

## 5b. Better than the original

1. A file that would lose something is held back before the first save, and the bar names what and how much, with a copy as the first choice: `what_a_save_drops_is_named_and_counted`.
2. Letters, labels and envelopes are at once a saved file beside the document, with a name that says what they are.
3. A new file from a template takes the name of the template instead of a number.
4. A CSV file can be edited without harm: what nobody touched is written back as it was. In Excel one saved change costs leading zeros, phone numbers and the end of long numbers.
5. A cell with an error says in one sentence which cell is to blame and why, and leads there: the text among the numbers, the empty divisor, the looked up number that stands in the list as text, the function that was meant. An error that came from elsewhere names the cell where it began. Excel names the kind of error and draws arrows. `kit/office/grid/tests/reason.rs`, `tests/browser/errors.mjs`, pictures `errors-*`.

The first three are small, the fourth and fifth are large.

## 5c. What disappoints someone from the original

Walked on 2026-12-24 with the first things such a person does in a new file.

| | What | State |
| --- | --- | --- |
| 1 | A customer list as CSV loses zeros and phone numbers by one saved change | mended, better than Excel now |
| 2 | A CSV export with commas cannot be read by a German Excel | mended |
| 3 | After New slide the typed words went nowhere; PowerPoint writes the title | mended: `typing_on_a_new_slide_writes_its_title_and_leaves_a_written_one_alone` |
| 4 | A typed date shows `#######` instead of a wider column | mended: `a_date_widens_its_column_and_one_undo_takes_both_back` |
| 5 | `1/2` became 2 January for a German reader, not 1 February | mended: `typed_values_are_read_the_german_way` |
| 6 | An address at the start of a line became `Www.` | mended: `an_address_at_the_start_of_a_line_keeps_its_small_letter` |
| 7 | A PDF for an e-mail lay in the cloud and had to be fetched from there | mended: Export saves to the device |
| 8 | Two people cannot write in one file | mended for documents, workbooks and presentations |
| 9 | Calibri and Cambria were replaced, lines broke elsewhere | mended in 0.3.0, fonts of the same widths come along |
| 10 | Text in a shape of a sheet opened a window | mended: written in the shape, browser test `a text is written in the shape itself`, pictures `shape-text-*` |
| 11 | Typing fast into cells that hold something mixed old and new text, and going to a cell by the name box could end in the wrong one | mended, found by a test that failed one time in five: `what is typed before the last answer came replaces the cell…`, browser test `what is typed ahead of the sheet lands in its cells…` (red on the old state, 50 runs of the case that failed are green) |
| 12 | The same template opened in two windows at the same moment: one of them came back to the start page | mended, walked with three windows in a real a.cloud: three files, three names |
| 13 | On a phone the controls of a show stood outside the screen, the end of the show too | mended: `on a phone every control of the show can be reached` |
| 14 | Heads stood left over numbers that stand right in six templates, the line of the frozen column ran through the merged title, an average showed ten decimals | mended in both languages, pictures `icons-sheet-*`; `the line of what is frozen passes below a cell merged across it…` |
| 15 | A key right after a click in a sheet could reach the cell chosen before, when the engine was busy | mended: `what is typed right after a click is entered behind the click, however long it takes` |
| 16 | Word had no ruler on the left, margins could not be pulled, tab stops could not be set at all | mended: both rulers with margins to pull, tab stops by a click, moved, pulled off, and a window with alignment and leaders; `tests/browser/ruler.mjs`, pictures `icons-document-1440-*`, `tab-stops.webp` |
| 17 | Nobody had tried two people filling cells at the same time at full speed | thought to hold after one test, and did not: see 21 |
| 18 | A German document got English words: "Page 1 of 3" in the footer, "December 24, 2026" on the cover; the list of figures stayed empty and no cross-reference found an "Abbildung" | mended: `kit/office/word/tests/local.rs`; the window lists everything there is to refer to, its choices are no longer cut off |
| 19 | "Page x of y" and another place for the page number did nothing, without a word, when the footer already had a number, as in our own templates | mended: the footer keeps its words, one undo takes it back; `a_footer_of_ones_own_keeps_its_words_and_gets_the_number_as_asked`, seen by a second window in the real cloud |
| 20 | Every German date of the menu "Date and time" was refused; charts, diagrams, text art and ready made tables came with English samples; triggers in presentations were called "ctrTitle 0"; seven refusals said only that it does not work here | mended: `tests/browser/inserted.mjs`, `tests/browser/refusals.mjs`, `the_ready_made_tables_are_german_in_a_german_document`, pictures `inserted-*`. About 1,000 entries of all ribbons were pressed once with a cursor and once with everything marked: no error of the page |
| 21 | **Writing together could put text into the wrong place.** Beside two columns with the same content the cell of the other person jumped one column to the left, and what they typed went over other values. In presentations a letter could land in the line of the other, in a table one row or column too high or too far left; in documents too, and a column put in while somebody types in the table ended working together | mended: a guess about moved rows and columns is checked by calculating it, and the caret goes where the merge puts its letter instead of being guessed a second time. `who_types_beside_columns_that_are_alike_stays_in_their_own` (red in round 4 on the old state), `who_writes_beside_lines_that_are_alike_stays_in_their_own` for documents and presentations, `who_writes_in_a_table_stays_in_their_cell…`, `who_stands_at_the_end_of_a_line…`; run with up to 3,000 rounds |
| 22 | The first letters typed right after a choice in a menu were lost | mended: `what is typed at once after a choice in a menu arrives` |
| 23 | A window closed in the middle of a word lost 3 to 12 letters | mended: a.cloud asks while something is on its way, and nothing else; walked in the real cloud, closed 0, 20, 300 and 900 ms after the last letter, all words there; `leaving is asked about only while something written is still on its way`, `what is written alone is unsaved until the file is stored…` |
| 24 | Whoever only clicked a folder for new files got "You do not have permission" and no file | mended: the question asks for changes at once, and "Only read" is explained and asked again; walked in the real cloud, `a folder Office may only read is not taken, and the question stays` |
| 25 | A second window of one's own showed one's own face, and two faces to the others | mended: `shows one face per person, the window that is in front, and never oneself`, `a second window of one person shows no face of its own, and one face to the others` |
| 26 | Cropping in a document: a window with numbers that always began at 0, and the rest of the picture was stretched | mended: edges, scale and place stay, `a_cropped_picture_says_what_is_cut_away_and_keeps_its_scale` |
| 27 | A picture just inserted was not selected, its tab had to be found | mended: selected at once, as in Word |
| 28 | On a phone a wide picture reaches past the screen in the flowing view | mended for pictures, charts, shapes and groups: they are shown as wide as the text, the file keeps their size, and pulling at a handle changes it by the same share. Typing in 1500 paragraphs with 60 such pictures: median 14.7 ms against 13.6 without. `a wide picture fits a phone, and the file keeps its size`, `a_picture_shown_smaller_stays_so_while_somebody_writes_beside_it`; [picture](pictures/wide-picture-375-light.webp). Left as they are: text boxes, drawing canvases and what lies in a table |
| 29 | A new table in a German workbook was called `Table1`, its headings `Column1` | mended: `Tabelle1`, `Spalte1`; `a_table_without_headings_gets_german_ones_in_a_german_workbook` |
| 30 | A new comment on a cell that had one wrote over it, also over the one of somebody else; an empty comment was taken; there was no `Shift+F2` for a note | mended: a comment is answered, a note is edited, `a cell that has a comment is answered, never written over, and a note is edited`, pictures `note-*` |
| 31 | A window opened right after an arrow key still meant the cell before | mended for every window of the three apps: it waits for the step before it; found by the test of 30 |
| 32 | After closing a pane beside a sheet no key reached the sheet any more | mended for all three apps: `closing a pane gives the keys back to the file, in all three apps` |
| 33 | About 25 usual keys of Excel did nothing, `F5` loaded the page again, `Ctrl+-` took a whole row away without asking | mended: formats (`Ctrl+Shift+1`, `4`, `5`), `Ctrl+2` to `5`, `F4` once more, `F5`, `Ctrl++` and `Ctrl+-` ask about cells, the menu of a cell by `Shift+F10`, in German `Ctrl+Shift+F`, `K`, `U` in all three apps; `chords.test.ts`, `tests/browser/keys.mjs`, pictures `keys-*`. `F8` extends the selection and the bar below says so, `Shift+F4` finds the next cell with the pane closed. `Ctrl+'` takes the formula of the cell above and `Ctrl+"` its value, on a German keyboard `Ctrl+,` and `Ctrl+;`, where `Ctrl+.` is the date (the place of `;` was looked up, comma and point are from memory). In documents `Ctrl+Shift+-` and `Alt+X` were tried too, `Ctrl+F2` prints in all three apps. `F11` and `F12` belong to the browser |
| 34 | A key pressed at once after choosing an object was lost, the command still counted as switched off | mended for all three apps: the engine decides, the old list only greys the buttons; `the German keys for bold, italic and underlined work in documents and presentations` |
| 35 | Whoever lost the access to an open file read "Not saved, trying again" for ever, and could not keep the last words | mended, walked with a second account in a real a.cloud in a document, a sheet and a CSV file: it says so at once, tries no more, and puts what is unsaved on the device; `a file one may no longer reach is not tried again, what was typed can still be put on the device`, `a save refused because the file is out of reach ends the tries, a lost line does not`, pictures `gone-*`. The server stays closed as before (`tests/rights.rs`) |
| 36 | When a right changed while the file was open, the note said that the file had changed | mended: it names the right; `a right that changed is named, and not covered by the news of a newer version` |
| 37 | `Ctrl+Home` right after `Enter` counted from the cell before and led to a wrong one, `Shift+Home` after a selection to the right ended in the wrong column | mended: the target is found where the selection lives, hidden and frozen lines counted; found by a test that failed five times in eight under load, now green twelve times in twelve; `home_leads_to_the_first_cell_and_extends_from_the_cell_one_began_in` |
| 38 | A new German document lay on American paper (Letter), so it printed with wrong edges on A4 | mended: A4 with the margins of the German Word, the English one on A4 like all other templates |
| 39 | Not only Calibri and Cambria, also Arial, Times New Roman and Courier New were drawn with other widths; the score card named only the first two | mended with the fonts of the line above |
| 40 | German text was not checked at all, slides and sheets not even in English | mended: one check for all three programs, see the lines on spelling |
| 41 | The German templates for slides said that their text was English, so PowerPoint would mark all of it, and quotes came out English | mended, also for a new German presentation; `text_without_a_language_speaks_that_of_the_rest`, `quotes_follow_the_language_of_the_text` |
| 42 | In a document a right click on another word than the marked one offered help for the marked one | mended: the caret goes to the word under the pointer, a click inside the selection keeps it; `a right click beside the selection means the word under the pointer` |
| 43 | After an update of Office an open file went on alone with the old edition, without a word and until the page was loaded again; with two windows the second save ended as "changed by somebody else" | mended: at the next pause everything is saved, the old windows put their words together one after the other, and the new edition opens at the same place. Walked in a real a.cloud with two windows and somebody typing the whole time: a document three times with 109, 100 and 56 words, all in the file, both windows with the same words again after 5 to 6 s. A sheet (45 entries) and a presentation came back at their place too, there the second window was not compared. `after an update of the app a document is saved and asks for the new one in a pause, at the same place`, `a cell being typed and an open window hold the new app back`, `who comes with a file saved outside the room and who sits in it end with the same text` |
| 44 | Every save refused because the file had changed left its upload behind; after 40 of them within an hour the cloud took nothing more from this person (413), and Office asked again with every key | mended: a refused upload is given back at once, and after a failure the next try comes after 15 s. Walked: 45 refused saves in a row, all answered, 0 uploads left; `after a refused save writing on does not ask again with every key` |
| 45 | In the list of slides a key worked on the state before the last click: whoever clicked a slide and pressed Delete at once deleted another one | mended: clicks and keys take turns; `Delete right after a click takes the slide that was clicked, and quick arrows are all counted` |
| 46 | A running show knew its slide only by number and drew it once: it jumped to another slide when somebody put one in before it, and changes by others were not seen | mended: it stays on its slide, shows changes at once, and the drawing of the pen stays with its slide; `a running show stays on its slide and shows what another changes, and the drawing stays with it`, `a_running_show_stays_on_its_slide_while_others_change_the_file` |
| 47 | On a tablet with a keyboard nothing typed after a tap on a cell arrived | mended, one tap still leaves the keyboard on the screen closed: `after a tap on a cell the keys of a keyboard go into it` |
| 48 | A formula marked "hidden when the sheet is protected" could still be read in a protected sheet: in the formula bar, by "Show formulas", in the watch pane, by "Evaluate formula" and in the answers of the error check | mended in all of them, and the keys for the cell above give only the value; `no_way_of_asking_tells_a_hidden_formula`, `a_hidden_formula_of_a_protected_sheet_is_not_told` |
| 49 | What was typed right after a click on a tab of the ribbon was lost, the tab had taken the keys | mended: the file keeps them, also in the middle of a cell; `what is typed after a click on a tab goes into the file` |
| 50 | Rich text: paragraphs lost indents, spacing and tabs, hidden words and stars vanished, bold headings came back thin | mended in the wrapper, see the line on export |
| 51 | On a phone the grips of a chosen cell took the taps meant for its neighbours, 14 px around | mended: a short tap goes to the cell under it, a pull still widens the choice; `a tap beside a grip chooses the cell under it, a pull at the grip widens the choice` |
| 52 | A letter on its way in the very moment of an update of Office was asked for without end: the window was not saved any more and did not take over the new edition, seen three times in a real a.cloud | mended: the closed room ends the asking, what was on its way goes into the file; `an update of the app while a word is on its way holds nothing up and loses nothing`; walked again with 253 and 282 words in one title at four words a second, the first counted on the picture, none missing |
| 53 | After an update a slide came back without the chosen shape and the caret, what was typed next went nowhere | mended: `after an update of the app a slide is written on where the caret stood`, `on a slide the chosen shapes and the place in their text come back` |
| 54 | What was typed while a file still opened was lost | mended in all three editors: `what is typed while a document opens is written into it, in order` and three more in `early.mjs`. Left: 0.21 s in which there is no frame during an update (CORE-REQUESTS 22) |
| 55 | The start page knew only the 100 files opened last: the search missed every older one, and nothing led to them | mended: `every_file_ever_opened_is_found_by_the_words_of_its_name`, `the search asks for every file ever opened, and more are shown on request`; while searching the templates step aside, so a phone shows what was found |
| 56 | Whether a file was shown before the second part of its engine came hung on chance: a comparing function of a hash table could lie in the second part, and a new build of slides waited for it | mended in `kit/office/build.sh`: all functions of that kind lie in the first part; `rest.mjs`. The three engines are 1.1 MB smaller on the line by the way |

Known and left: when even the text between two people is made of the very letters they type, nobody can tell which of them is new, and their lines can mix.

Points 1, 3, 6, 7 and 10 were also walked in a real a.cloud, and a date was typed there (4) in a column that was wide already. That walk showed that Export wrote a changed CSV another way than saving it; both write the same bytes now.

## 6. Worst lines, next

Grouped pictures and foreign PivotTables, which are only announced, not kept.

## Rights

| Case | Proof |
| --- | --- |
| A stranger, on every address with a file or a folder | `a_stranger_reaches_nothing_by_any_address` |
| A right taken back | `a_right_taken_back_ends_every_way_to_the_file` |
| Only reading allowed: a copy yes, the file never | `who_may_only_read_gets_a_copy_but_never_writes_the_file` |
| The list of someone else | `nobody_changes_the_list_of_someone_else` |
| A removed person | `a_removed_person_leaves_nothing_behind` |
