# Score card of the wiki

Yardstick: Confluence Cloud, as described in Atlassian's public help. State of 2026-12-23.

**How to read it.** Weight 3 is used daily, 2 weekly, 1 rarely. *Works* needs a proof: a test in `tests/` (real PostgreSQL, no mocks of own code), a test in `page/`, or a **run**, a scripted browser session on a real a.cloud. *Part* and *missing* say what is not there. `CR n` is an entry in `CORE-REQUESTS.md`.

Pages of the public help that were read: create, edit and publish; delete, restore or purge; restrictions; move, copy and hide; search; shortcuts and autocomplete. Everything else about Confluence below comes from the titles of its help index and from general knowledge of the product, and is not checked line by line.

## 1. Functions

### Pages

| Weight | Function | State | Proof or gap |
| --- | --- | --- | --- |
| 3 | Create a page, empty at once, cursor in the title | works | run 1, `a_new_page_opens_empty_and_takes_a_template_until_it_is_published` |
| 3 | Write: headings, lists, checklist, table, panel, expand, code, contents, status, date, picture by paste or drop | works | runs 2 and "picture in text", `pictures_in_a_text_become_attachments_and_only_true_pictures_are_shown` |
| 3 | Draft saved by itself, private to its author | works | run 2, `drafts_are_private_and_publishing_over_a_newer_version_asks_first` |
| 3 | Lost connection: the text stays and is saved when it returns | works | run "states", `page/draft.test.ts` |
| 3 | Publish, publish with a note, without notifying watchers | works | runs 3 and 4 |
| 3 | Edit together at the same moment with cursors | **missing** | CR 9. Instead: own drafts, a hint who else is writing, no silent overwriting: `two_people_publishing_at_once_do_not_overwrite_each_other`, run "conflict" |
| 3 | Page tree: levels, emoji, stays open, new page inside, menu per page, drag to move or reorder, arrow keys | works | runs "tree" and "menu", `the_tree_holds_the_way_to_the_page_and_the_branches_opened_before`. The branch of a page opened by a link stays closed: CR 4 |
| 2 | Move, reorder, move to another space | works | runs 8 and "tree", `pages_move_with_their_children_only_with_edit_rights_on_both_sides`. On a phone pages move with the dialog, which puts them last |
| 2 | Copy, also with child pages | works | `copying_takes_children_labels_and_files_along` |
| 2 | Templates, built in and own per space | works | `templates_make_pages_and_belong_to_one_space` |
| 2 | Tick a checklist item while reading | **missing** | CR 3. Edit, tick, publish |
| 2 | Archive, trash, restore, delete for good | works | run 10, `trash_and_archive_take_the_subtree_along_and_restore_brings_it_back`, `old_trash_is_emptied_every_day` |
| 2 | Child pages in the text, link to a page | part | `page/page.test.ts`. The search for a page is a dialog from the menu, not in the slash menu: CR 3 |
| 1 | Emoji and cover colour, full width | works | `the_look_labels_reactions_and_marks_of_a_page_are_kept`. The colour marks the title bar, no banner: CR 5 |
| 1 | Publish at a set time | works | done in a running a.cloud: planned 8 seconds ahead, published on time in the name of the author. `a_draft_is_published_at_the_planned_time`, `a_planned_draft_waits_when_the_page_or_the_right_changed`, `a_plan_can_be_taken_back_and_lies_in_the_future`. A restart of the server can stop it: CR 10 |
| 1 | Blog posts | **missing** | was not in the former app; a space for news does the same job for small teams |
| 1 | Whiteboards, databases, automation | **missing** | products of their own; a.cloud has diagrams, tables and flows as other plugins |

### Versions

| Weight | Function | State | Proof or gap |
| --- | --- | --- | --- |
| 2 | List of versions, look at one | works | run 9 |
| 2 | Compare two versions | works | word by word, `a_changed_paragraph_shows_its_changed_words`, `long_unchanged_stretches_are_folded`, `page/changes.test.ts`. Formatting and pictures are not compared |
| 1 | See on the page that others changed it since the last visit, with a way to the changes | works | `a_page_says_when_others_changed_it_since_the_last_visit` |
| 2 | Restore a version | works | run 9, `restoring_a_version_publishes_it_again` |

### Working with others

| Weight | Function | State | Proof or gap |
| --- | --- | --- | --- |
| 3 | Comments, replies, resolve, reopen, edit, delete | works | run 5, `comments_form_threads_that_are_resolved_and_reopened` |
| 3 | Comment on a passage | part | a comment can quote words of the page; it does not start from the selection and the words are not marked: CR 3 |
| 3 | Mention people | works | run 5, `mentions_watchers_and_space_watchers_hear_of_a_change_once` |
| 3 | Notifications | part | reach people with a grant of their own; in a space open to everyone nobody else: CR 1 |
| 3 | New comments and versions appear by themselves | works | run "live": comment, version, title in the tree and label of someone else after 0.23 s; `others_with_the_page_open_hear_of_every_change`. Whoever loses the right while reading gets an unclear message: CR 2 |
| 2 | Watch a page or space, star, reactions, labels | works | run 6, `the_look_labels_reactions_and_marks_of_a_page_are_kept` |
| 2 | Attachments with download | works | run "attach". Dropping a file beside the text: CR 6 |
| 1 | Who read a page | missing | the bare number of readers told nobody anything and was taken out after the third review |

### Finding

| Weight | Function | State | Proof or gap |
| --- | --- | --- | --- |
| 3 | Search titles and texts while typing, by beginnings of words | works | run 7, `search_finds_titles_and_texts_by_their_beginning_and_ranks_titles_first` |
| 3 | Filter by space, label, time, person, titles only | works | `search_filters_and_ignores_trash_and_drafts` |
| 2 | Filter by part of the tree; find a page by the name of a file on it | works | `search_stays_below_a_page_and_knows_the_names_of_files` |
| 1 | Search inside files | **missing** | waits for CR 8 |
| 3 | Start page with drafts, changes of others, visited, starred | works | pictures in 1440, 768 and 375 |
| 2 | Pages in the search of the whole cloud | part | run "global search"; not for people without a grant of their own: CR 1 |

### Spaces and rights

| Weight | Function | State | Proof or gap |
| --- | --- | --- | --- |
| 2 | Create, change, archive, delete a space; personal space | works | `tests/spaces.rs` |
| 3 | Roles for people, groups and everyone; a revoked right ends at once | works | `people_groups_and_everyone_get_the_role_they_were_given`, `a_revoked_right_ends_at_once` |
| 3 | Restrict reading or editing of a page and all below it | works | run "restrict", `a_view_restriction_hides_the_page_and_everything_below_it`, `an_edit_restriction_lets_others_read_and_comment_but_not_change` |
| 1 | Ask for access to a locked page | **missing** | the page answers as if it did not exist, on purpose |
| 2 | Export page or space | part | Markdown and one web page with its pictures inside, 200 pages in a file, larger spaces in parts: run "export", `a_big_space_is_exported_in_parts_and_erased_with_all_its_files`. PDF and Word wait for CR 8 |
| 1 | Import | part | Markdown files, several at once: run "import" (221 ms), `markdown_files_become_pages_for_those_who_may_write`, `what_was_read_is_written_the_same_way`. Word waits for CR 8 |

## 2. The ten most frequent tasks

Clicks and keys, without the typing of the text itself. Ours are counted from the scripts of the runs. The help of Confluence gives steps but no counts, so its column counts the steps the help names; *not stated* where the page read does not name them. Seconds in Confluence could not be measured, there is no account to measure with.

| Task | Wiki | Confluence, steps in its help |
| --- | --- | --- |
| Create a page | 1 (`c`) | 2 (Create, Page), or a shortcut |
| Publish | 1 | 2 (Publish, then Publish in the window) |
| Edit | 1 (`e`) | 1 (`e`) |
| Comment | 3 (`m`, line, `Ctrl+Enter`) | not stated |
| Add a label | 2 (label button, `Enter`) | not stated |
| Search and open | 2 (`/`, result) | 2 (`/`, result) |
| Move a page | 1 drag, or Shift and an arrow key; 4 with the dialog | 4 (menu, Move, target, Move) |
| Restore an old version | 4 (menu, History, Restore, confirm) | not stated |
| Lock a page for one person | 4 (menu, Restrict, person, Save) | 4 or more (Share, access, Restricted, person) |
| Restore from the trash | 2 (Trash in the side column, Restore) | 5 (menu, settings, Content, Trash, Restore), administrators only |

The comment takes one click less than before, because the field has the focus when it opens (run "menu").

## 3. Clearly better

1. **Publishing and creating take one step** each, where the yardstick asks for a place and access in a window first.
2. **Whoever may edit a page can bring it back from the trash**, with its child pages and in its old place, as long as the page above it is there. In the yardstick only administrators can, and the page returns to the top of the space.
   Proof: run 10, `trash_and_archive_take_the_subtree_along_and_restore_brings_it_back`.
3. **Restrictions on editing hold for everything below a page.** In the yardstick only those on reading do.
   Proof: `an_edit_restriction_lets_others_read_and_comment_but_not_change`.
4. **A space leaves as one file** that opens in every browser, pictures included, or as Markdown.
   Proof: run "export", `a_page_and_a_space_are_exported_in_tree_order`.
5. **A page moves with Shift and an arrow key** in the tree, without a window. Proof: run "tree".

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

## 5. Looks

Every screen was looked at in pictures: start, spaces, all pages, page, editor, history, search, trash, settings; export and import at 1440 light only.

| | Light | Dark |
| --- | --- | --- |
| 1440 | all | all, German |
| 768 | all | all, German |
| 375 | all | all, German |

States: empty (trash, new page, templates), missing page, lost connection while writing and publishing, slow connection (the page before stays until the next one is there).

Accessibility: axe-core (WCAG 2.1 A and AA) finds nothing on start, spaces, all pages, page, editor, history, search and trash at 1440 light. The first 45 stops of Tab on each of them all have a name, but for the divider of the side column, which belongs to a.cloud. Not tried with a real screen reader.

Found this way and corrected: red and green in the comparison that were too pale to read, a raw "failed 0" when the connection was lost, saving that did not start again after a failed publish, cut lines in the comparison, exports without their pictures, numbered lists exported without numbers.

## 6. What a strict reviewer who prefers Confluence would say

- "I cannot see my colleague type." True, and the largest gap: CR 9.
- "I cannot publish with Ctrl+Enter." True, the text and the title keep that key: CR 3.
- "The tree does not show where I am when I come from the search." True: CR 4.
- "The text comes after the frame of the page, and pushes the child pages down." Up to 0.3 s later, measured in four openings: CR 3.
- "I tick my tasks on the page." Not here yet: CR 3.
- "Reading does not look exactly like writing." It does now, for every kind of block; only the tool bar moves the text by some lines.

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

Third review (2026-12-23), point by point:

| Point | State | Proof |
| --- | --- | --- |
| 1. The tree shows where I am | part | pages below the home page stand on the first level, marked and in view after creating, also after a reload; deeper pages wait for the platform (CR 4). Run "r3", `front.test.ts` |
| 2. Comments start at the text | open | waits for the selection and marks in `RichText` (CR 3) |
| 3. The comment field looks like a field | part | picture of the person beside it, on top of the panel, newest comment below it, `Ctrl+Enter` sends; the edge is missing (CR 3) |
| 4. Phone | done | an address shows the page, a tap opens the panel, "back" closes it. Run "r3" at 375 |
| 5. "Home" once | done | the bar names the space, the pages above are links over the title, the home page stands in the tree only |
| 6. Texts, news | done | all texts read again, 20 taken out, 13 rewritten; the overview shows twelve changes of others with "New" or "Changed" since the own last visit. `the_overview_marks_what_others_changed_since_the_last_visit` |
| 7. Speed of a page | done | 81 to 40 ms, section 4 |

## 7. Verdict

Not finished. All functions of the former app but PDF and Word work. What is open with weight 3 waits for the platform: writing together, comments from the selection, notifications in spaces open to everyone.
