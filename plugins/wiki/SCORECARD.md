# Score card of the wiki

Yardstick: Confluence Cloud, the real product, as its public help describes it. State of 2026-12-23.

**How to read it.** Every line names a function of Confluence. Weight 3 is used daily, 2 weekly, 1 rarely. *Better*, *equal* and *worse* compare what a user can do and how many steps it takes. A proof is a test in `tests/` (real PostgreSQL, no mocks of own code), a test in `page/`, or a **run**, a scripted browser session on a real a.cloud. `CR n` is an entry in `CORE-REQUESTS.md`.

**What the comparison rests on.** There was no Confluence account, so nothing was tried or timed there. The letter in the column *Help* names the page of `support.atlassian.com/confluence-cloud/docs/` a line comes from. A line with **–** is not covered by a page that was read; it comes from titles in the help index or from general knowledge, and its verdict is an estimate.

| | Page of the help | | Page of the help |
| --- | --- | --- | --- |
| a | create-edit-and-publish-a-page | k | restore-archived-pages-to-the-page-tree |
| b | insert-elements-into-a-page | l | use-labels-to-organize-your-content |
| c | keyboard-shortcuts-markdown-and-autocomplete | m | use-folders-to-organize-your-work |
| d | comment-on-pages-and-blog-posts | n | add-a-status-to-your-page-or-blog |
| e | search-for-pages-and-posts | o | add-a-reaction-to-any-content |
| f | delete-restore-or-purge-a-page | p | use-home-to-jump-into-work-and-see-whats-happening |
| g | move-copy-and-hide-pages, archive-pages | q | set-up-your-space-homepage |
| h | add-or-remove-page-restrictions | r | create-a-page-from-a-template, create-a-template |
| i | share-content-outside-your-space-with-access-links, make-a-space-public-with-anonymous-access | s | import-content-into-confluence-cloud, export-content-to-word-pdf-html-and-xml |
| j | watch-pages-spaces-and-blogs, subscribe-to-email-notifications | t | insert-the-task-report-macro, add-action-items-and-mentions |
| | | u | view-insights-on-pages |

## 1. Functions

### Pages

| Weight | Function of Confluence | Help | Ours | Proof, or what is missing |
| --- | --- | --- | --- | --- |
| 3 | Create a page | a | **better** | one key or one click, empty at once, cursor in the title; there two steps. Run 1, `a_new_page_opens_empty_and_takes_a_template_until_it_is_published` |
| 3 | Write: headings, lists, action items, table, panel, expand, code, quote, contents, status, date, emoji, pictures | b, c | equal | runs 2 and "picture in text", `pictures_in_a_text_become_attachments_and_only_true_pictures_are_shown`. Decision items and charts from a table are missing |
| 3 | Draft saves itself | a | equal | two seconds after the last letter. New pages: `drafts_are_private_and_publishing_over_a_newer_version_asks_first`, `page/draft.test.ts`. Published pages: `a_page_has_one_draft_that_everybody_writes_and_anybody_publishes`. After a lost connection the text stays and is saved later: runs "states" and "restart" |
| 2 | Bring back a discarded draft | a | **better** | for a day, from the history; there it is gone for good. `a_discarded_draft_comes_back_for_a_day`, run "back" |
| 3 | Publish with a note, with or without telling watchers | a | **better** | one click, the note is optional; there a window with place and access comes first. Runs 3 and 4 |
| 3 | Publish with `Ctrl+Enter` | c | equal | from the text and from the title, run "blocks" |
| 3 | Up to 30 people write in one page at once | a | equal | one draft per page, cursors and names of the others, published by anyone who may edit, versions name everybody: `tests/together.rs`. Run "thirty": 30 editors with three accounts, each with a browser profile of its own, typed at the same time; all 30 showed the same text and nothing was missing in the version. Run "restart": the server stopped for 17 seconds, what was typed meanwhile arrived 3 seconds after it was back. Limits in section 8 |
| 3 | Page tree: levels, emoji, stays open, new page inside, drag | g | equal | runs "tree" and "menu", `the_tree_holds_the_way_to_the_page_and_the_branches_opened_before`. The branch of a page opened by a link opens by itself, run "branch" |
| 3 | Tick an action item while reading | t | equal | one click, 82 ms until it is saved, no new version, nobody is told. Run "tick" (six fast clicks on two items all kept), `a_tick_changes_the_page_but_makes_no_version_and_tells_nobody`. With the keyboard, too: Tab to the box, space, still there after loading again, run "keys on a task" |
| 2 | Tasks: who does it, by when, a list of the own ones, a report by space, person, state, day, label and author | t | equal | mention a person in an item and add a date. "Tasks" lists the own ones, or everybody's, by day, late ones in red, and ticks them on the spot; 200 at first, then more: `a_long_list_of_tasks_can_be_shown_to_its_end`; the first five stand on the overview. `a_task_belongs_to_the_person_in_its_line_and_the_earliest_day_comes_first`, `tasks_on_pages_one_may_not_see_stay_hidden`, run "tasks". The report filters like the one there: `tasks_are_narrowed_by_day_label_and_author`. Inside a page it stands ready made instead of with filters: the tasks of the space, the late ones, those on the pages below, those on pages with a label, and the own ones: `tasks_are_gathered_from_the_pages_below_and_from_those_with_a_label`, 53 to 91 ms with 10,000 pages below. The import from Confluence keeps the label of a report. By person or day only on the screen "Tasks" |
| 2 | Status of a page with a colour, ready ones and own ones | n | equal | two clicks, while writing and while reading. Four ready ones, own ones up to 24 letters. `a_status_is_set_by_those_who_may_edit_and_offered_again_in_the_space`, runs "tasks" and "back". It shows at once, there after publishing; an own one is offered to everybody in the space, there only to its author, so here a team keeps the same words |
| 2 | Move, reorder, to another space | g | **better** | one drag, or Shift and an arrow key, for whoever may edit on both sides; there about five steps with the window and rights of an administrator. `pages_move_with_their_children_only_with_edit_rights_on_both_sides`. The window offers only places the page may go to, with the page above each: `a_page_is_offered_only_places_it_may_move_to`. A page pulled out of a restricted branch keeps its readers until somebody opens it, unless the new place has readers of its own: `a_page_pulled_out_of_a_closed_branch_stays_closed`, run "pulled out" |
| 2 | Copy, also with child pages | g | equal | `copying_takes_children_labels_and_files_along`. Words can be put before all titles of the branch or replaced in them, as there: `a_branch_is_copied_with_other_words_in_its_titles`, run "copy a branch". Links and included pages inside the branch lead to the copies: `links_inside_a_copied_branch_lead_to_the_copies`. A copy of a page that only some may read is read by the same people, and by the copier alone when several restrictions held above it: `a_copy_is_read_by_no_more_people_than_its_source` |
| 2 | Change several pages at once: move, archive, delete, label | g | equal | in the menu of a space; up to 200 pages, narrowed by title, longest unchanged first to clean up. Labels are added and taken away. Either all pages change or none, and the page that stands in the way is named: `several_pages_are_labelled_moved_and_removed_in_one_step`, `one_page_that_cannot_be_changed_stops_all_and_is_named`, run "several pages". With 13,000 pages the list needs 50 to 94 ms; a label on one page 39 ms, on 20 pages 156, on 200 pages 1.5 s |
| 2 | Templates | r | equal | 24 in two languages, in groups, with search and preview; own ones per space, saved from a page or written on their own, changed at any time by whoever may edit: `a_template_is_written_and_changed_without_a_page`. They hold their pictures themselves, also when the page they came from is gone: `a_template_keeps_its_pictures_when_the_page_is_gone`, `a_picture_leaves_with_the_last_template_that_shows_it`. Words not saved yet survive a reload, and of two windows none overwrites the other silently, run "forms". Labels go along, and `{{Customer}}` in a template becomes a field to fill in, as with the variables there: `a_template_brings_its_labels_and_asks_for_its_gaps`. `{{Size: small | large}}` offers a choice, as there: `a_gap_can_offer_choices`. A template can be offered in all spaces by whoever runs its space, and only they change it from then on; there it takes an administrator of the whole site: `a_template_for_all_spaces_is_in_the_hands_of_who_runs_its_space`, run "templates for all". There are many more ready ones. `templates_make_pages_and_belong_to_one_space` |
| 2 | Archive and restore | g, k | **better** | with everything below; there only in the Premium plan. `trash_and_archive_take_the_subtree_along_and_restore_brings_it_back` |
| 2 | Trash: restore, delete for good | f | **better** | whoever may edit restores, with the child pages, in the old place; there an administrator does, and the page returns to the top of the space without the rights it had from above. Run 10, `a_page_never_comes_back_without_the_restriction_from_above` |
| 2 | Lists inside the text: child pages, tasks, pages with a label, changed last; another page inside this one; link to a page | b, t | equal | from the slash menu, `[[` and a few letters for a link. A link follows the title of its page when it is renamed, as there: `a_link_shows_the_new_title_of_its_page_to_those_who_may_see_it`. The latest posts of the blog and the tasks of the space that are late, too: `a_page_shows_the_latest_posts_and_the_tasks_that_are_late`, run "blocks in a page". Everybody sees in them only what they may see: `tests/fills.rs`. An archive, a Markdown file and the import from Confluence keep them. Run "blocks" |
| 1 | Excerpts | b | equal | one section of a page, or its start, is shown on other pages and changes with it. There a part is marked in the text and may have a name; here a heading is chosen in the menu of the page, one per page, and the choice stays when the heading gets other words: `a_page_shows_one_section_of_another_and_follows_it`. Whoever may not read the source sees neither text nor title: `an_excerpt_is_shown_and_chosen_only_by_those_who_may`. Copies: `a_copied_branch_shows_its_own_excerpts`. Run "excerpt": 64 to 85 ms for the page that shows it. An archive keeps a link in its place. The slash menu offers the eight changed last, see CR 3 |
| 1 | Layouts in columns | b | **missing** | CR 3 |
| 1 | Folders | m | equal | a page with pages below does the same; there is no kind of its own without a text |
| 1 | Emoji, cover, full width | q | equal | `the_look_and_marks_of_a_page_are_kept`, `a_cover_is_uploaded_moved_and_copied_by_those_who_may_edit`; in the browser a picture was uploaded, moved with the mouse and stood there after a reload. Moving with the keys needs a click first, see `CORE-REQUESTS.md` |
| 1 | Publish at a set time | a | equal | `a_draft_is_published_at_the_planned_time`, `a_planned_draft_waits_when_the_page_or_the_right_changed`. Any minute, as there |
| 1 | Blog posts in a space | d | equal | a blog in every space, by month, newest first, with own drafts and a mark for what is new. Posts have comments, labels, versions and restrictions like pages and stay out of the tree: `posts_stand_in_the_blog_by_day_and_not_in_the_tree`, `others_see_new_posts_marked_but_no_drafts_and_nothing_restricted`, `a_post_never_gets_into_the_tree_but_a_copy_of_it_can`, `the_day_of_a_post_is_set_by_hand_but_never_ahead` |
| 1 | Ask the assistant: find, read, list tasks, draft a page, comment | – | equal | it does what the person may do and nothing more, and a draft stays a draft until the person publishes it: `tests/assistant.rs`. Not tried with a real assistant |
| 1 | Whiteboards, databases, automation | – | **missing** | products of their own; a.cloud has them as other plugins |
| 1 | Write without a connection | – | equal | a page that is open goes on, and the words arrive once the connection is back, runs "restart" and "flush". Whoever loads the page again or closes the tab before that is asked first. A new page cannot be started without a connection; whether it can there was not looked up |

### Versions

| Weight | Function of Confluence | Help | Ours | Proof, or what is missing |
| --- | --- | --- | --- | --- |
| 2 | List of versions, look at one | a | equal | run 9. An administrator of the space can delete an old version: `an_old_version_is_deleted_by_an_admin_and_the_rest_still_compares` |
| 2 | Compare two versions | a | equal | word by word, `a_changed_paragraph_shows_its_changed_words`, `page/changes.test.ts`. Below a paragraph stands what changed in its look: bold and the like, links, headings, lists, boxes, pictures: `a_changed_look_is_told_although_the_words_stay` |
| 2 | Restore a version as a new one | a | equal | run 9, `restoring_a_version_publishes_it_again` |
| 2 | See what changed since the last visit | – | **better** | a mark on the page and on the overview leads straight to the comparison. No page of the help that was read has it. `a_page_says_when_others_changed_it_since_the_last_visit` |

### Working with others

| Weight | Function of Confluence | Help | Ours | Proof, or what is missing |
| --- | --- | --- | --- | --- |
| 3 | Comments with replies, resolve, reopen, edit, delete | d | equal | run 5, `comments_form_threads_that_are_resolved_and_reopened`. A comment, an answer or a change that was not sent waits with its passage and its mentions when the panel is closed, the page is left or loaded again, with a mark "Not sent": run "half", "an unsent note is kept once and the oldest give way" in `page/page.test.ts`. Closing the tab loses it (CR 3) |
| 3 | Comment on a passage | d | equal | select words, press the button above them, write. The words are marked in the text, a click on them opens their comment first. Run "passage", `page/reading.test.ts`, `comments_form_threads_that_are_resolved_and_reopened` |
| 1 | Comment on a picture | d | **worse** | a comment can be about the page, not about a picture in it: CR 3 |
| 3 | Mention people | t | equal | run 5, `mentions_watchers_and_space_watchers_hear_of_a_change_once`. Whoever mentions somebody who may not see the page reads so above it for a day and lets the person in from there: `whoever_mentions_somebody_without_access_learns_it`, run "unseen", 19 to 24 ms |
| 3 | Notifications of mentions, tasks and watched pages | j | equal | also for people who are in only because the space is open to everyone: `whoever_is_in_through_everyone_is_told_and_finds_pages_like_the_others`. A summary once a day for whoever switches it on: `whoever_wants_it_hears_once_a_day_what_others_changed`, `the_summary_names_nothing_from_closed_spaces_and_restricted_pages` |
| 3 | Changes of others appear by themselves | a | equal | run "live": comment, version, title in the tree and label after 0.23 s; `others_with_the_page_open_hear_of_every_change`. Text appears when it is published, there while it is typed |
| 2 | Share a page with a few words | – | **worse** | up to 20 people, picked by name or by their whole mail address, get a notification with the words and the link; whoever may not see the page is named before anybody is told: `a_page_is_shared_with_a_few_words`, `nobody_is_told_of_a_page_that_one_of_them_may_not_see`, run "share". Whoever runs the space lets them in with the same press, into the space with a role or onto a restricted page, and reads before what that opens; anyone else is told who can do it: `whoever_runs_the_space_lets_people_in_while_sharing`, `a_restricted_page_opens_while_sharing_to_nobody_but_the_chosen`, run "let in". There groups and addresses of people without an account, too: CR 6 |
| 2 | Watch a page or a space, see who watches and change that | j | equal | one key, `w`, as there. Whoever may edit sees who watches the page or the whole space, adds people, who are told, and takes them off: `whoever_edits_a_page_sees_who_watches_it_and_changes_that`, run "watchers" |
| 2 | Labels | l | equal | run 6. What is typed narrows the suggestions, those of the space first, then those of all the others: `known_labels_of_a_space_are_only_for_those_who_see_it`. Enter adds, a press adds or takes off, several in a row all arrive, run "labels in a row" |
| 2 | Reactions | o | **worse** | there any emoji, here six, until the kit has a field to choose one: CR 6. They stand, on pages and on comments, for everyone who may read them: `whoever_reads_a_comment_can_react_to_it` |
| 2 | Attachments | b | equal | run "attach". A file can be dropped on the page. A file of the same name becomes a new version, the older ones stay with person and day, can be opened and deleted, and stay out of search and export: `a_file_of_the_same_name_becomes_a_new_version_of_it`, `a_cover_shows_the_newest_version_and_pasted_pictures_stay_apart`, run "versions of a file". A deleted file waits 30 days in the trash of its space and comes back with its versions: `a_deleted_file_waits_in_the_trash_and_comes_back`, `a_file_deleted_for_good_takes_its_versions_along`, `files_leave_the_trash_after_thirty_days`, run "trash of files". A picture in the text follows the newest version, also in the exports: `a_picture_in_the_text_follows_the_newest_version_of_its_file`. Five files chosen at once arrive, all of them, run "several". A file can have 250 MB, there 100 unless an administrator changes it; one of 200 MB took 1.5 s in the same machine, run "large" All files of a space stand in one list, narrowed by name and kind, newest, largest or by name first, with their number and size, and the page of each one press away: `all_files_of_a_space_stand_in_one_list_without_those_on_closed_pages`, 47 to 73 ms with 10,000 files, run "files of a space". It shows up to 400 at once, the rest is reached by narrowing |
| 1 | Reading time | u | equal | from two minutes on, `page/page.test.ts` |
| 1 | Who has seen a page, and how often | u | **missing on purpose** | it watches colleagues while they read. There it needs a paid plan |

### Finding

| Weight | Function of Confluence | Help | Ours | Proof, or what is missing |
| --- | --- | --- | --- | --- |
| 3 | Search while typing | e | equal | one field, in the bar at the top, from every page of the wiki with `/`; the words stand in the address, so back and reload show them again: run "one bar". While one types on any page, up to five pages with these letters in the title appear below the field, those of the space first, and open with arrow and Enter, after 28 to 31 ms: run "suggestions". fifty hits, then "Show more" to the last one: `a_long_list_of_hits_goes_on_to_the_end_without_a_page_twice`; with 13,000 pages the next fifty came after 20 to 101 ms in the browser, run "show more". the words found are marked in title and passage, in the dialogs that look for a page, too: run "marked". Run 7, `search_finds_titles_and_texts_by_their_beginning_and_ranks_titles_first`; when it finds little, other forms of the word count too ("ships" finds "ship"), run "forms". They come in a moment after the own hits, because the search of a.cloud needs 0.7 s: CR 7. The last word of a page of 200,000 letters is found: `a_very_long_page_is_kept_and_found_by_its_last_word` |
| 2 | Search signs: "very words", OR, NOT or a minus, a star at the end | e | equal | the same signs for pages, comments and files; a single word in quotes is that word only: `quotes_ask_for_the_very_words`, `a_search_takes_choices_and_leaves_out_words`, `comments_and_files_follow_the_same_signs`. A star inside a word is not known here. On 10,000 pages, run "signs": a phrase 67 to 86 ms, a phrase of words that stand on every page up to 270 ms, a word left out that stands on nearly every page 300 to 480 ms |
| 3 | Filters: space, several people, several labels, time, pages or posts, below a page, titles only | e | equal | `search_filters_and_ignores_trash_and_drafts`, `search_stays_below_a_page_and_knows_the_names_of_files`, `several_labels_and_people_and_the_kind_narrow_a_search`. Comments and files are kinds of their own, too, as there; when there are few pages, comments follow by themselves: `comments_are_found_by_the_beginning_of_their_words`, `comments_are_found_only_by_those_who_see_the_page`, `search_stays_below_a_page_and_knows_the_names_of_files` |
| 3 | Home: go on where one stopped, news, drafts, starred | p, e | equal | visited pages with space and time, own tasks, then what others changed, drafts, starred pages. `the_overview_shows_what_others_changed_since_the_last_visit_and_nothing_else`. Below that, three tabs like there: new for me, people I follow, popular (where most people reacted or commented in two weeks; who only read a page is never counted). Following is one entry in the menu of a page or one word on the overview, and tells of new pages. `following_somebody_shows_their_pages_and_tells_of_new_ones`, `popular_pages_come_by_reactions_and_comments_and_never_by_who_read_them`. There the feed can also be edited as a page of the company |
| 2 | Lists of the own pages: visited, created, drafts, favourites | p | equal | "Your pages" in the side bar, a tab each, from the overview with one click; every list goes on to its end: `the_lists_of_ones_own_pages_go_on_to_the_end`, `a_page_leaves_the_own_lists_when_the_right_is_gone`. 24 to 43 ms with 13,000 pages, 100 rows 28 to 36 ms, run "your pages". Cannot be narrowed by words there, for that is the search |
| 3 | Home page of a space | q | **better** | cover, description, pages, recently changed and who looks after it stand there at once; there one builds it from macros. `the_home_page_shows_the_space_its_changes_and_who_looks_after_it`. There it is freer |
| 2 | Search over the whole site | e | equal | run "global search", also for those who are in through everyone |
| 1 | Search inside files | e | equal | PDF, Word, Excel, PowerPoint, OpenDocument (text, sheet, slides), Markdown, web pages, text and CSV, read a moment after they are attached; the result shows the passage: `words_inside_files_are_found_by_those_who_may_see_the_page`, `words_in_workbooks_slides_and_open_documents_are_found`, `words_on_every_page_of_a_pdf_are_found`, `words_stay_whole_however_a_pdf_places_them`, `a_pdf_tells_what_the_codes_of_its_fonts_mean`, `forms_inside_a_pdf_are_read_and_a_circle_of_them_ends`, run "papers". A PDF is read eight pages at a time, so a long one does not end at the limits of the server: one of 43 pages whole, one of 126 pages up to the limit below, a scan has no words, as there. Since 0.3.2 the wiki reads PDF files itself. In 13 files, from LibreOffice, Chromium and others, against `pdftotext`: every word found but for one line set squeezed on purpose; spaced letters and filled in forms are found, which `pdf-extract` missed. 600 damaged files: no crash, 65 before. 300 pages take 0.2 to 0.3 s instead of 1.25, natively. Not read: files with AES encryption, even if they open without a password, and fonts that do not say what their codes mean. The first 200,000 letters of a file count; a workbook with 780,000 cells is read that far, and a file that takes more than the server allows stays without words and holds nothing up. With 10,000 files of 1,040 words each 60 to 90 ms, the middle of 15. |

### Spaces and rights

| Weight | Function of Confluence | Help | Ours | Proof, or what is missing |
| --- | --- | --- | --- | --- |
| 3 | Rights for people, groups and everyone | i | equal | four roles, `people_groups_and_everyone_get_the_role_they_were_given`, `a_revoked_right_ends_at_once`. Own roles are missing |
| 3 | Restrict who sees or edits a page | h | **better** | reading *and* editing hold for everything below; there editing does not, and the free plan has none of it. `a_view_restriction_hides_the_page_and_everything_below_it`, `an_edit_restriction_lets_others_read_and_comment_but_not_change` |
| 2 | Links for people without a right or an account | i | **missing** | a plugin cannot offer a public page: CR 13. There it needs a paid plan |
| 1 | Give a page to another owner | – | equal | by the owner or whoever runs the space, to anyone who may edit there; the new one is told: `a_page_goes_to_another_owner_with_all_that_comes_with_it`, run "owner" |
| 1 | Ask for access | h | equal | whoever opens the address of a locked page can ask, with a sentence. Those who may allow it are told and answer on the page with one click; the person is told, too. A locked page and one that does not exist look the same, so nobody learns whether it exists. `tests/asking.rs`, run "ask" |
| 2 | Create, change, archive, delete a space; personal space | – | equal | `tests/spaces.rs` |
| 2 | Shortcuts of a space in the side bar | – | equal | one press in the menu of a page, or in the settings, where they are put in order. The name follows the title, and nobody sees a shortcut to a page they may not read: `shortcuts_of_a_space_stand_in_their_order_and_follow_the_title`, `only_an_admin_sets_shortcuts_and_nobody_sees_one_to_a_closed_page`, run "shortcuts". They lead to any `https:` or `mailto:` address too, open in a new tab, and stand in one order with the pages: run "links" (new tab, English and German, 390 px; the answer in 67 ms, seen after 177 to 228 ms), `a_shortcut_leads_to_the_web_and_only_an_admin_sets_it`, `an_address_leads_to_the_web_or_to_a_mailbox_and_nowhere_else`. An archive of the space keeps them, and an admin who brings it in gets them back in their order: `an_archive_of_a_space_keeps_its_shortcuts_for_an_admin` |
| 2 | Export | s | **worse** | a zip archive of web pages or Markdown, with folders like the tree, pictures, files and working links, for whoever may read; there for administrators. `a_space_leaves_as_an_archive_and_comes_back_whole`, `large_files_leave_with_the_export_whole`. A page or up to 200 pages of a space as one Word file, with counted lists, joined cells, panels, code, pictures and contents to click: `a_page_exported_to_word_comes_back_the_same`, `a_space_exported_to_word_has_a_list_of_its_pages`, run "paper", looked at in LibreOffice, not tried in Word itself. A PDF takes one step more than there: print the web page. CR 8 |
| 2 | Import of documents | s | equal | Word, Markdown, HTML and text, several at once: `markdown_files_become_pages_for_those_who_may_write`, `a_word_document_keeps_its_headings_lists_and_tables`, `a_word_document_becomes_a_page_with_its_pictures`, run "word". From Word come headings, lists, tables with joined cells, links, footnotes, code, contents and pictures in their size. Google Docs come as a downloaded Word file, there from the account directly. Comments come with their person, day, words marked and replies, up to 1,000 in a file: `the_comments_of_a_word_document_come_along`, and when there are more, a comment says how many are missing. Tracked changes in Word are taken as accepted, drawings keep only their name. Tried with files written by pandoc, LibreOffice and python-docx, **not with one from Microsoft Word** |
| 1 | Move a whole space in | s | equal | a zip of this wiki, folders of Markdown, the HTML and the XML export of a Confluence space, see below |

**What the import from Confluence takes over:** tree and order, titles, texts, headings, lists, task lists, tables with joined cells, code, info, tip, note and warning boxes, panels, expand, status, dates, table of contents, child pages, links between pages, links to old addresses with a page number, pictures, attached files (up to 250 MB each, larger ones are named in the report) and, from XML, labels and comments: threads, the words they are about, whether they are resolved, the day and the account name of the person. An account that is only a code is shown as "Someone". Nobody can change the words of an imported comment; an administrator can delete it. Mentions keep the name as plain text. A page that was restricted there stays closed, with all below it: from XML it comes open only to the person who imports and the admins of the space, a page only some could edit is changed only by them, and the report names each one, for an account there says nothing sure about a person here: `a_page_restricted_in_confluence_stays_closed_after_the_import`, run "locks". Until 2026-12-25 such pages came in open to the whole space. The archive of this wiki does the same: `an_archive_of_a_space_says_which_pages_were_restricted`. Old versions come along from XML, the newest 20 of a page, with their day, the account name and the note, and can be read, compared and restored: `the_old_versions_of_confluence_come_along_with_day_and_name`, `only_the_newest_twenty_old_versions_come_along_and_the_report_says_so`; run "old versions": 40 pages with 25 versions each, the history opens in 71 ms. Nobody can pass a note of their own off as such a version: `a_note_never_passes_for_an_imported_or_restored_version`. **Not taken over:** older versions than these and very long ones, the names in a restriction, and comments of a web export. A web export does not say which pages were restricted; the import says so before one starts. Blog posts of an XML export come into the blog with their day (`blog_posts_of_confluence_keep_their_day`); a web export does not say which pages are posts, there they become pages. Other macros keep only their text. Macros, mentions and pictures that did not come along are listed by page at the end, with a link to the page. A text that is too long for one page goes on in pages below. The import can be taken back with one step. Nobody is notified, and the pages do not fill the overview of others.
Proof: `comments_of_confluence_keep_their_person_day_and_thread`, `nobody_changes_the_words_of_an_imported_comment_but_an_admin_deletes_it`, `many_and_very_long_comments_all_come_along`, and an invented export with 5,000 comments on 50 pages on the running server; `a_web_export_of_confluence_is_brought_in`, `an_xml_export_of_confluence_is_brought_in`, `a_very_large_export_is_unpacked_in_steps`, `files_too_large_for_one_step_are_unpacked_in_parts`, `a_right_that_was_taken_away_stops_the_work`, `broken_markup_never_makes_a_broken_page`, `what_is_no_archive_or_holds_no_pages_is_named`.
Large files, on the running server on 2026-12-24, run "large": two archives with a file of 200 MB each came in within 45 s together, a space with three such files left in four archives within 112 s, and all three files were the same byte for byte. **A fault found by that run:** until then every page with a file of 1 MB or more was left out of an export, named as "could not be read", because the server refuses to hand over exactly 1 MiB at once. The test app does not refuse it: CR 8.
**Not proven:** the archives in these tests are invented after the known structure of the exports. There was no account to make a real one, so **the import was never tried with an export of a real Confluence**. An upload can have 256 MB.

## 2. The ten most frequent tasks

Clicks and keys, without the typing of the text itself. Ours are counted from the scripts of the runs. The right column counts the steps the help names; *not stated* where the page read does not name them.

| Task | Wiki | Confluence, steps in its help |
| --- | --- | --- |
| Create a page | 1 (`c`) | 2 (Create, Page), or a shortcut |
| Publish | 1 | 2 (Publish, then Publish in the window) |
| Edit | 1 (`e`) | 1 (`e`) |
| Comment | 2 (`m`, `Ctrl+Enter`) | not stated |
| Add a label | 2 (label button, `Enter`) | not stated |
| Search and open | 2 (`/`, result) | 2 (`/`, result) |
| Move a page | 1 drag, or Shift and an arrow key; 4 with the dialog | 4 (menu, Move, target, Move) |
| Restore an old version | 4 (menu, History, Restore, confirm) | not stated |
| Lock a page for one person | 4 (menu, Restrict, person, Save) | 4 or more (Share, access, Restricted, person) |
| Restore from the trash | 2 (Trash in the side column, Restore) | 5 (menu, settings, Content, Trash, Restore), administrators only |

| Tick an item | 1 | 1 |
| Give a page a status | 2 (Add status, choice) | 2, while writing |

No task takes more steps than there, where the help states them.

**Once more after writing together was built:** the first ten were walked in the browser with one script on a real server, all to the end, and editing after a restore starts from the restored text. Found and corrected: after `m` one had to click into the field first, and what was typed before that ran other shortcuts.

**On a phone:** the first ten were done by touch at 375 pixels, run "phone", all ten to the end, and nothing is wider than the screen. Creating takes two taps there (`+`, Create page). Found and corrected: the dialog for moving showed eight pages of another space before the page with exactly the name that was typed; the name of the space was cut to two letters while writing, because the state of saving stood there twice; restoring had the arrow of an upload.

## 3. Clearly better

1. **Creating and publishing take one step** each, where Confluence asks for the kind of page, and for a place and access, first.
2. **Whoever may edit a page brings it back from the trash,** with its child pages and in its old place. In Confluence an administrator has to, and it returns to the top of the space. Proof: run 10.
3. **Restrictions on editing hold for everything below a page.** In Confluence only those on reading do. Proof: `an_edit_restriction_lets_others_read_and_comment_but_not_change`.
4. **A space leaves as an archive that comes back whole,** for everyone who may read it, and an import can be taken back with one step. Proof: `a_space_leaves_as_an_archive_and_comes_back_whole`, run "zip".
5. **A page moves with Shift and an arrow key** in the tree, without a window. Proof: run "tree".
6. **One click shows what others changed since the last visit.** Proof: `a_page_says_when_others_changed_it_since_the_last_visit`.

## 4. Speed

Measured on 2026-12-23 in the browser of a signed-in person, from sending the request until the whole answer had arrived, so the network on the machine and the check of the session count too. Release build of a.cloud (49d1ecae), PostgreSQL 16, 2 cores shared with the browser, one space with 10,000 published pages in three levels, 2,000 of them hidden from the member by restrictions. 12 calls each, in milliseconds: the middle one and the second slowest. The plugin was built with the release profile; `acloud-plugin dev` builds it less optimised, and it is slower then.

| | Administrator | | Member | |
| --- | --- | --- | --- | --- |
| | middle | slow | middle | slow |
| Start | 31 | 42 | 43 | 49 |
| Spaces | 19 | 27 | 23 | 25 |
| Tree of the space | 31 | 35 | 35 | 41 |
| Page | 40 | 55 | 59 | 65 |
| Page with 20 child pages | 36 | 42 | 44 | 53 |
| Editor | 34 | 37 | 46 | 53 |
| History with comparison | 34 | 44 | 42 | 49 |
| Search, common word | 81 | 92 | 73 | 84 |
| Search, two words | 57 | 69 | 70 | 100 |
| Search, one letter | 68 | 85 | 86 | 95 |
| Search by label | 47 | 52 | 51 | 58 |
| Settings, trash | 39 | 50 | 47 | 58 |
| Open a branch | 30 | 36 | 28 | 32 |
| Save a draft | 23 | 28 | 25 | 32 |
| Publish | 56 | 64 | 53 | 62 |
| Comment | 29 | 34 | 33 | 38 |
| Star, labels | 25 | 29 | 26 | 29 |
| Move a page | 39 | 52 | 40 | 47 |
| Restrict a page with 20 below it | 81 | 166 | 77 | 166 |

First view, from the address until the page can be used: middle 0.3 to 0.6 s, slowest 0.7 s. Straight after a restart 1 to 1.7 s, from an earlier round.

Opening a page took 81 before. One query now asks for marks, labels, reactions, draft and news together, the child pages come from the tree, the names are looked up once, and the known labels are loaded when labels are edited. That is 167 statements in the database, counted with those of the platform, instead of 263.

**Not reached:** every middle is below 100 ms, but the second slowest call of restricting a page with 20 below it takes 166 ms. The first view after a restart of the plugin takes longer than a second.

### After three years: 13,000 pages with everything around them

Measured on 2026-12-25 on the server 4e3818f9, 9 calls each, middle and second slowest in milliseconds, as an administrator. Before: 13,000 pages with one version each, 5,000 comments, 167 visits. After: 101,000 versions, 55,000 comments, 300,000 visits, 20,000 labels, 10,000 favourites, 20,000 tasks, 10,000 files. A member differs by at most 20.

| | Before | | After | |
| --- | --- | --- | --- | --- |
| | middle | slow | middle | slow |
| Overview | 36 | 40 | 35 | 38 |
| Page | 41 | 49 | 38 | 43 |
| History | 32 | 33 | 27 | 28 |
| Pages visited last | 15 | 17 | 12 | 13 |
| Own tasks | 32 | 38 | 39 | 42 |
| Several pages at once | 36 | 37 | 40 | 42 |
| Files of the space | 38 | 38 | 37 | 39 |
| Search, one word | 73 | 75 | 83 | 92 |
| Search, two words | 80 | 81 | 92 | 99 |
| Search, very words | 87 | 89 | 101 | 122 |
| Search, a word on no page | 41 | 43 | 102, now 67 | 109, now 69 |
| Editor | 39 | 44 | 48 | 53 |
| Publish | 29 | 33 | 30 | 32 |
| Comment | 14 | 15 | 13 | 14 |

First view with all of it, six times each: overview 0.27 to 0.34 s, page 0.28 to 0.31 s, search 0.32 to 0.36 s, editor 0.28 to 0.31 s.

Mended: a search that finds no page asks the comments too, and looked closely at each of them. Now the longest word is compared first. Nothing takes over 200 ms. **Not reached:** very words, 101 instead of 100.

### An empty cloud, and an update

Run on 2026-12-25 with an own database, only the wiki, no mail server, no data. Every screen says what to do, in English at 1440 and German at 390. Mended: the first screen names the import; "Try another name" stood in a list of spaces that had none yet; the dialog for a new space starts in the name, so name and Enter are enough; the home page that comes with a space said "Nothing to show yet" although three pages lay below it (`a_new_home_page_lists_the_pages_that_came_with_the_space`).

Update from 0.1.0 with a space, versions, a comment, a label, a restriction and a favourite to 0.2.0: pages, versions, label, favourites, search and the draft were there afterwards. A page open for reading goes on: a favourite is set and the next page opens. Until 0.92 an editor that was open while the update ran locked itself without a word; all words typed until then are kept, and loading the page again opened it.

Tried again on 2026-12-25 with `core-fix/unsaved` in the server and two people writing in one page through two updates: both go on at their place without a click, both see the same text, 3 to 5 letters of about 250 are missing for each at the change. The title lost everything since the last pause.

On 0.93.1, two people again, one typing the title, one the text, through four updates: the title is whole and keeps the cursor. In the text 1, 4, 8 and 16 characters typed while the page renewed were lost, everything before and after is there, and both publish the same text. While the title is being typed, the text of the others stands still; section 9 of `CORE-REQUESTS.md`.

### Tasks

Measured on 2026-12-23 with 20,000 tasks on 10,000 pages, on a build of `acloud-plugin dev` with a.cloud 6496f3cd, 15 calls each, middle and second slowest in milliseconds. A member: overview 89 and 100, own tasks 56 and 62, everybody's 65 and 69, done ones 55 and 61. An administrator: overview 50 and 59, own tasks 34 and 43, everybody's 72 and 81. The other tables of this section were measured before the move to 6496f3cd.

The new filters, measured the same way on 2026-12-23 with 20,060 tasks: late ones 47 and 49, this week 41 and 43, with a label 74 and 87, by author 28 and 31; an administrator 51 and 63, 45 and 50, 77 and 79, 29 and 31. The page for asking 9 and 10. Search for a page by its title in the dialogs 16 to 23. Import of a Word file 80 to 130; one with 9 MB of text is refused after about 115 with "too long for one page".

The blog, measured the same way with 3,000 posts in one space of 13,000 pages: first posts 29 and 36, the hundredth step back 32 and 35, a post 39 and 42; an administrator 76 and 77, 80 and 83, 90 and 95. axe finds nothing on both screens.

### With much data, on 0.93.1, before the core gets faster

Measured on 2026-12-25 on a.cloud 335dd949 (release build), the wiki as `acloud-plugin dev` builds it, PostgreSQL 16 on the same machine, 4 cores shared with the browser. 13,282 pages, 13,023 of them in one space, 20,056 tasks, 19,843 labels, 10,014 files, 3,000 posts, one page with 1,000 comments and 500 versions. 20 calls each from the browser of a signed-in person until the whole answer had arrived, in milliseconds: the middle one and **the slowest**. Bytes are what went over the line, compressed. The machine varies by up to a quarter from run to run.

*Queries* is one answer: those of the wiki, those of the core, and, on top of both, how often the core asked `SELECT now() = statement_timestamp()` before a query to see whether the connection is alive. Work the core does in the background at that moment is counted too. *Calls* is a whole opening of the address without scripts, styles and pictures; the live channel and the news are two of them, joining the room of the editor two more.

| Page | Administrator | bytes | queries | Member | bytes | queries | calls |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Start | 55, 60 | 2,144 | 8 + 62, 64 | 70, 76 | 2,261 | 8 + 67, 69 | 7 |
| All pages of a space with 13,000 | 37, 48 | 1,551 | 5 + 48, 46 | 37, 41 | 1,400 | 5 + 62, 54 | 8 |
| Home page of that space | 84, 96 | 2,807 | 20 + 87, 92 | 87, 108 | 2,652 | 21 + 104, 104 | 9 |
| Page with 1,000 comments and 500 versions | 79, 93 | 5,479 | 14 + 83, 88 | 87, 102 | 5,414 | 15 + 85, 84 | 8 |
| The same, comments open | 87, 97 | 5,496 | 14 + 81, 87 | 86, 103 | 5,431 | 15 + 98, 99 | 8 |
| History, 500 versions | 58, 65 | 4,476 | 10 + 74, 78 | 57, 66 | 4,391 | 11 + 76, 81 | 7 |
| Page with 87 KB of text | 58, 66 | 3,816 | 13 + 68, 72 | 57, 91 | 3,699 | 14 + 66, 71 | 8 |
| Editor, 87 KB of text | 80, 88 | 3,726 | 19 + 84, 75 | 73, 82 | 3,733 | 20 + 71, 69 | 10 |
| Blog, 3,000 posts | 46, 53 | 1,955 | 7 + 67, 62 | 46, 53 | 1,807 | 7 + 53, 54 | 8 |
| Tasks, 20,000 | 66, 77 | 1,546 | 5 + 53, 51 | 71, 105 | 5,150 | 5 + 56, 54 | 7 |
| Files, 10,014 | 65, 85 | 3,321 | 7 + 66, 61 | 63, 75 | 3,154 | 7 + 51, 52 | 7 |
| Trash and archive | 47, 54 | 2,013 | 8 + 54, 55 | 45, 59 | 1,847 | 8 + 82, 78 | 7 |
| Search, a word on 10,000 pages | 95, 111 | 5,692 | 4 + 48, 46 | 88, 116 | 5,636 | 4 + 49, 47 | 7 |
| Search, no hit | 86, 101 | 1,562 | 6 + 67, 60 | 82, 105 | 1,470 | 6 + 52, 51 | 8 |
| Several pages at once | 64, 79 | 6,660 | 7 + 68, 63 | 60, 72 | 6,554 | 7 + 67, 62 | 7 |

Every middle is below 100. The slowest of 20 is above it for the search, for the home page of the large space, for the page with 1,000 comments and for the tasks of a member. More than three quarters of all queries are the core's, and nearly every query has one before it that only asks for the connection.

Mended meanwhile, what was the wiki's own: the check of rights reads the list of spaces once instead of once for each page. The large query of the search takes 10 to 18 percent less, tried 25 times in turn with the old one (67 to 61, 49 to 40), the rare word stays at 9.

What is left is reading things nobody asked for. A page that loads one part again makes the handler read all of them. `core-fix/wants` lets it ask; the wiki's half is ready there. From key to answer while searching: 116 to 80, the editor after somebody else's change 83 to 41.

### A large space: 10,000 pages, six levels deep

Measured on 2026-12-23 on the same machine, server and plugin as release builds. The space came from a zip archive with 10,000 Markdown files: 2, 13, 79, 420, 1,872 and 7,615 pages on the six levels. Seven runs with 15 calls each, as administrator, in milliseconds. In four of them the database held 22,000 pages in three large spaces, in three only this space. The two cores are shared by server, database and browser, and the runs differ by up to the factor two, so the table names the lowest and the highest of the seven middles, the middle of them, and the highest of the second slowest calls. *Every branch open* is the worst case: all 2,323 branches were opened before, so the tree sends the 2,000 pages it shows at most (200 KB).

| | Tree closed | | | Every branch open | | |
| --- | --- | --- | --- | --- | --- | --- |
| | range | middle | slow | range | middle | slow |
| Start | 27 to 49 | 33 | 53 | 26 to 49 | 29 | 53 |
| Home page of the space | 49 to 109 | 73 | 117 | 92 to 156 | 98 | 166 |
| All pages | 28 to 88 | 40 | 93 | 69 to 122 | 77 | 128 |
| Page on level six | 40 to 102 | 72 | 106 | 82 to 139 | 90 | 155 |
| Page with the most child pages | 41 to 99 | 73 | 101 | 81 to 139 | 110 | 183 |
| Editor | 33 to 90 | 63 | 104 | 76 to 131 | 86 | 136 |
| Search in the space, one word | 120 to 138 | 122 | 174 | 91 to 137 | 121 | 167 |
| Search, two words | 93 to 143 | 125 | 179 | 101 to 146 | 127 | 170 |
| Open a branch | 12 to 25 | 14 | 29 | 12 to 26 | 15 | 29 |
| Export | 29 to 91 | 32 | 110 | 68 to 118 | 102 | 126 |

From the click in the tree until the other page shows: middle 129 with the tree closed (113 to 230), 233 with every branch open (149 to 263). First view: 0.4 to 1.0 s, middle 0.9 s; with every branch open 0.4 to 1.1 s, middle 1.0 s.

Search by how often the word occurs, in three runs with 10,000 pages: a word on no page 37 to 68, on few pages 39 to 68, two words 49 to 137, **a word on every page 128 to 137**. In the database with 22,000 pages: 64 to 100, 80 to 95, 93 to 182 and 146 to 205.

Since then the search reads only the lines of the right first letter. The middle of 15 runs with 13,000 pages, before and after, one database: a word on no page 56 and 33, a word on 10,000 pages 105 and 71, three such words 110 and 82. The slowest single runs still reach 122.

**Reached:** with the tree closed, the middle of the runs is below 100 ms for every page.
**Not reached:** search for words that are on thousands of pages (93 to 146). Four other ways to write the query were tried; the gain was smaller than the differences between the runs. It needs the full text search of the platform (CR 7). With every branch open, the page with the most child pages and the export reach 110 and 102. The first view goes over one second at times.

Found by measuring and corrected:
- **The tree of a space with 13,000 pages took 60 of the 105 ms of a page.** The database guessed far too many rows and prepared for them. Now the query walks only along the opened branches: page 50 ms instead of 105, on the development server, middle of 15 calls. No other query of 11 views for two people is prepared like that (19,600 plans read).
- **An archive with 10,000 files could not be imported,** although that is the limit the import names: the first step used up its computing time and failed three times. Reading the names is twice as fast now, and the pages are planned a thousand at a time. `more_pages_than_one_step_plans_keep_their_order`
- Only the 200 branches opened last were kept, so in a large tree the upper ones went first and took everything below along. Now the tree is read from the top along the opened branches. Beyond 2,000 pages the deepest open branches come when they are opened.

| Import and export | Time |
| --- | --- |
| Import of 10,000 Markdown pages, six levels, 500 pictures | about 7.5 minutes, no step repeated |
| Export of these 10,000 pages, web pages or Markdown | 92 s and 109 s, the archive checked with `unzip -t` |
| Import of 2,000 Markdown pages, 100 with a picture | 65 s |
| Import of 1,500 pages from 113 MB of XML | 158 s in the only run that was timed to its end, 30 s of it a pause after one step that used too much computing time. The step was repeated and nothing was lost. It did not happen in three later runs, the cause is not known |
| Export of 2,000 pages, web pages or Markdown | 14.5 s |

The work runs in steps in the background, the page shows how far it is by itself and can be left.

## 5. Looks

Every screen was looked at in pictures: start, spaces, all pages, page, editor, history, search, trash, settings. Restrictions, icon and cover at 1440 light and 375 dark in German; a page with a cover at 1440 light and 375 dark. Import, its result, taking it back, its failure and export at 1440 light, 768 dark, 375 light and 375 dark in German; templates at 1440 light, 768 dark and 375 dark in German.

| | Light | Dark |
| --- | --- | --- |
| 1440 | all | all, German |
| 768 | all | all, German |
| 375 | all | all, German |

The new screen of tasks was looked at with 1440 light in English, 768 dark and 375 dark in German; the status at 1440 light and 375 dark.

States: empty (trash, new page, templates), missing page, lost connection while writing and publishing, slow connection (the page before stays until the next one is there).

Accessibility: axe-core (WCAG 2.1 A and AA) finds nothing on start, spaces, all pages, page, editor, history, search, trash, export and the result of an import at 1440 light; start, home page of a space, settings and a page with comments were checked again after the fifth review, start, home page, tasks and a page with comments after the move to a.cloud 6496f3cd, and tasks, history, editor and the page for asking after the new filters. The first 45 stops of Tab on each of them all have a name, but for the divider of the side column, which belongs to a.cloud. Not tried with a real screen reader.

Found this way and corrected: red and green in the comparison that were too pale to read, a raw "failed 0" when the connection was lost, saving that did not start again after a failed publish, cut lines in the comparison, exports without their pictures, numbered lists exported without numbers.

## 6. What a strict reviewer who prefers Confluence would say

- "I typed, went to another page at once, came back, and Publish asked me for another letter." Mended with 0.87: the words are there and go out with "Publish", 185 ms, run "flush".
- "Where are my macros?" Child pages, tasks, lists by label, changed last, included pages, contents, panels and expand are there. Excerpts are, too. Columns are not: CR 3.
- "I cannot send a page to a customer." True: CR 13. An export is a file, not a link.

A strict reviewer also read the whole code without knowing its reasons and found 15 faults. All are corrected, most with a test in `tests/branches.rs`:

- Moving or trashing a page took hidden pages below it along, and moving them to a space of one's own opened them. `nobody_takes_hidden_pages_along`
- A page restored without the page above it lost the restriction of that page. `a_page_never_comes_back_without_the_restriction_from_above`
- Deleting for good took archived pages below along. `archived_pages_are_not_deleted_with_the_page_above`
- An archived space could still be changed. `an_archived_space_is_for_reading_only`
- A first draft saved late hid a newer version; restoring a version deleted the own draft. `a_draft_remembers_the_version_it_was_written_on`
- A few very long comments closed the page for everyone. `many_long_comments_never_close_a_page`
- Exports ended after 200 pages without a word; large spaces could not be deleted. `a_big_space_is_exported_in_parts_and_erased_with_all_its_files`
- A comment on a private page told its title to the person mentioned. `a_note_on_a_private_page_tells_nobody`
- **Without a test of their own:** the nightly emptying of the trash failed on restricted pages (the test app does not refuse what the server refuses to jobs); two moves at the same moment could make a circle; more than 300 spaces; lost answers that looked like empty lists; typing after a refused discard.

The reviews of the lead session, what is open:

| Review | Open point |
| --- | --- |
| Third | the edge of the comment field (CR 3) |
| Fourth | nothing. Writing together is built as agreed, section 8 |
| Fifth | nothing. "Quote words from the page" is gone, comments start from the selection |
| Sixth, of 554f8b8 | nothing. Words found are marked since `@a-cloud/ui` 0.76.0. The pictures of the store were taken again after writing together was built |
| Seventh, of 0a00bc2 | filters of the tasks, import from Word and asking for access are there, and the ten tasks were walked at 375 pixels. Blog posts are there since, and words that were not saved arrive when the connection is back. The rights of a session are in use, section 8 |
| Eighth, of 8191363 | nothing. A new page with two windows of its author lost words; it has a room now, section 8. The export page has one row for each format, the status stands under the title as a quiet sign |
| Ninth, of 09d08c7 | nothing to mend, ready for the store; the open lines of this card go on |

## 7. Verdict

Not finished. Of the 62 functions above, counted without weight: 9 better, 45 equal, 4 worse, 4 missing. None with weight 3 is worse.

## 8. Writing together

A published page has one draft, shared by all who may edit it. A page that was never published is written in the same room, but only its author gets in. So two windows, or a window and a phone, are one draft there too.

| Question | Answer | Proof |
| --- | --- | --- |
| Who gets in? | Whoever may edit the page: `S edit`, and for every restriction that holds for it, its own and those from above, one of: the right in it, `S share`, being the owner. The lists are said again when a restriction changes or the page moves, and the editor locks within two seconds | `a_room_opens_only_to_those_who_may_edit`, `a_restriction_from_above_closes_the_room_and_opens_it_again`, `a_moved_page_takes_the_rights_of_its_new_space`, run "hard cases" |
| Two windows of the author on a new page? | One draft, both see each other's words, and nothing is lost after loading again, publishing from the second and going on in the first. After the first publication the room opens to all who may edit | `two_windows_of_the_author_write_one_new_page`, `a_new_page_stays_with_its_author`, run "two windows" |
| Who publishes? | Anyone who may edit. The others keep writing on top of the new version | `a_page_has_one_draft_that_everybody_writes_and_anybody_publishes`, run "together" |
| Is the last letter in it? | Publishing locks the editor, waits for the echo of what was typed, saves and only then publishes. 30 times typed and published at once, in three browsers side by side: nothing lost, 0.35 to 0.66 seconds | `publishing_waits_for_words_that_are_not_saved_yet`, run "last letter" |
| Whose version is it? | Everybody's who had the page open while the text changed | same tests |
| Title and pictures | Seen by the others at once | runs "hard cases" and "phone" |
| Discard | For everyone. The question names who else worked on it, and for a day anyone who may edit can bring it back | `a_discarded_shared_draft_comes_back_for_everyone`, run "hard cases" |
| Restoring a version | Replaces the draft, open editors start again from it, the draft can be brought back for a day | `a_restored_version_replaces_the_draft_and_keeps_it_for_a_day`, run "restore" |
| Ticks while others write | Are carried into the next version | `a_tick_while_others_write_is_not_lost` |
| Planned publishing | One plan per page. The right of the one who planned is checked when it is due | `a_shared_draft_is_published_at_the_planned_time` |
| Drafts from before | The own draft becomes the shared one if it starts from the current version and there is none yet. Any other stays readable until its author deletes it | `an_own_draft_from_before_stays_readable_until_it_is_deleted`, run "phone" (390 pixels, dark, German) |
| Browser of another member | Only the page that stored the last state may save the text | `only_the_page_that_stored_the_text_last_saves_it` |

Creating a page and opening its editor takes 50 ms, the middle of 15, the slowest 66. Opening the editor of a published page takes 40 ms, the middle of 15, the slowest 55.

**Limits:**

- A version names everybody who was in the editor while the text changed, also someone who only watched. The platform does not say who typed (CR 9).
- Whoever leaves the editor right after the last letter may leave these words in the room, not in the draft. The next person who opens the editor brings them in without doing anything. A plan made for later publishes without them if nobody opens the page before.
- Below more than nine restricted pages a guard has no room for more lists. There everybody keeps a draft of their own, and the second to publish is shown the changes first: `two_people_publishing_at_once_do_not_overwrite_each_other`. A save there names the state it started from; if another window saved since, the person chooses which text stays: `an_older_window_never_replaces_a_newer_draft_silently`, run "nine".

## The first ten things that disappointed

A walk as a person who comes from the original, on server 5aec211c, in the browser at 1440 and 390 pixels.

| # | What disappointed | Now |
| --- | --- | --- |
| 1 | One click on a file deleted it for good, without a question | it waits 30 days in the trash |
| 2 | A file of the same name lay beside the old one, without person or day | it is a new version, the older ones stay |
| 3 | A second quick click was lost and said "busy" | actions wait in a line |
| 4 | Half a label was saved when a suggestion was pressed, and suggestions ignored what was typed | typing narrows them, a press adds the whole one |
| 5 | Moving offered posts of the blog and pages one may not write to | only places the page may go to, with the page above |
| 6 | A question before deleting stood at the top of a long list, out of sight | it stands at its row |
| 7 | A picture in the text kept the old version of its file | it follows the newest |
| 8 | Publishing takes about a second, once in four runs three | waits on the core, section 9 of `CORE-REQUESTS.md`; the server needs 50 ms of it |
| 9 | No PDF in one step | waits on `render`, section 8 |
| 10 | No comment on a picture | waits on the editor, section 3 |
