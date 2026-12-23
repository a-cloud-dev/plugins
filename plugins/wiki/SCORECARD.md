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
| 3 | Edit together at the same moment with cursors | **missing** | CR 9, plan in section 8. Instead: own drafts, a hint who else is writing, no silent overwriting: `two_people_publishing_at_once_do_not_overwrite_each_other`, run "conflict" |
| 3 | Page tree: levels, emoji, stays open, new page inside, menu per page, drag to move or reorder, arrow keys | works | runs "tree" and "menu", `the_tree_holds_the_way_to_the_page_and_the_branches_opened_before`. The branch of a page opened by a link stays closed: CR 4 |
| 2 | Move, reorder, move to another space | works | runs 8 and "tree", `pages_move_with_their_children_only_with_edit_rights_on_both_sides`. On a phone pages move with the dialog, which puts them last |
| 2 | Copy, also with child pages | works | `copying_takes_children_labels_and_files_along` |
| 2 | Templates: twelve built in, in both languages, with a preview of the whole text while choosing; own ones per space | works | `templates_make_pages_and_belong_to_one_space`, run "tpl" |
| 2 | Tick a checklist item while reading | **missing** | CR 3. Edit, tick, publish. The server is ready: `PUT /pages/{id}/tick` changes the page without a version and without telling anybody, `a_tick_changes_the_page_but_makes_no_version_and_tells_nobody` |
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
| 3 | Start page: on top what others changed since the own last visit, with person and page, a click leads to the comparison; drafts, visited, starred | works | `the_overview_shows_what_others_changed_since_the_last_visit_and_nothing_else`, pictures in 1440 and 375 |
| 2 | Pages in the search of the whole cloud | part | run "global search"; not for people without a grant of their own: CR 1 |

### Spaces and rights

| Weight | Function | State | Proof or gap |
| --- | --- | --- | --- |
| 2 | Create, change, archive, delete a space; personal space | works | `tests/spaces.rs` |
| 3 | Roles for people, groups and everyone; a revoked right ends at once | works | `people_groups_and_everyone_get_the_role_they_were_given`, `a_revoked_right_ends_at_once` |
| 3 | Restrict reading or editing of a page and all below it | works | run "restrict", `a_view_restriction_hides_the_page_and_everything_below_it`, `an_edit_restriction_lets_others_read_and_comment_but_not_change` |
| 1 | Ask for access to a locked page | **missing** | the page answers as if it did not exist, on purpose |
| 2 | Export a page, a branch or a space | part | a zip archive with one file per page in folders like the tree, pictures and files beside them, links that still work, as web pages or Markdown: `a_space_leaves_as_an_archive_and_comes_back_whole`, `only_a_branch_and_only_visible_pages_leave`; checked with `unzip -t`. Also one long file for reading and printing, 200 pages in a file. PDF and Word wait for CR 8 |
| 2 | Import a whole space | works, see below | zip archives of this wiki, folders of Markdown (`an archive of 2,000 pages`, section 4), the HTML export and the XML export of a Confluence space |
| 1 | Import single files | works | Markdown, HTML and text, several at once: `markdown_files_become_pages_for_those_who_may_write`. Word waits for CR 8 |

**What the import from Confluence takes over:** tree and order, titles, texts, headings, lists, task lists, tables with joined cells, code, info, tip, note and warning boxes, panels, expand, status, dates, table of contents, child pages, links between pages, links to old addresses with a page number, pictures, attached files (up to 25 MB each) and, from XML, labels. **Not taken over:** comments, old versions, restrictions, mentions of people. Blog posts become ordinary pages at the top, other macros keep only their text. Macros, mentions and pictures that did not come along are listed by page at the end, with a link to the page; comments, old versions and restrictions are not listed. A text that is too long for one page goes on in pages below. The import can be taken back with one step. Nobody is notified, and the pages do not fill the overview of others.
Proof: `a_web_export_of_confluence_is_brought_in`, `an_xml_export_of_confluence_is_brought_in`, `a_very_large_export_is_unpacked_in_steps`, `a_right_that_was_taken_away_stops_the_work`, `broken_markup_never_makes_a_broken_page`, `what_is_no_archive_or_holds_no_pages_is_named`.
**Not proven:** the archives in these tests are invented after the known structure of the exports. There was no account to make a real one, so **the import was never tried with an export of a real Confluence**. An upload can have 64 MB (CR 8).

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
4. **A space leaves as an archive that comes back whole.** The web pages open in every browser without a server, links and pictures included, the same archive can be imported into another space, and an import can be taken back with one step.
   Proof: `a_space_leaves_as_an_archive_and_comes_back_whole`, run "zip".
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

### A large space: 2,000 pages, six levels deep

Measured on 2026-12-23 on the same machine with the build of `acloud-plugin dev`. The space came from a zip archive with 2,000 Markdown files, the database held 12,000 pages. Four runs one after the other with 15 calls each. The machine has two cores for server, database and browser, and the runs differ a lot, so the table names the lowest and the highest of the four middles, and the highest of the second slowest calls, in milliseconds. *Every branch open* is the worst case: all 627 branches were opened before, so the tree sends 2,000 pages at once (200 KB).

| | Tree closed | | Every branch open | |
| --- | --- | --- | --- | --- |
| | middle | slow | middle | slow |
| All pages | 26 to 49 | 52 | 52 to 86 | 96 |
| Page on level six | 42 to 68 | 74 | 70 to 114 | 126 |
| Page with the most child pages | 45 to 68 | 75 | 75 to 108 | 116 |
| Editor | 41 to 72 | 76 | 68 to 106 | 115 |
| Open a branch | 21 to 26 | 28 | 18 to 21 | 24 |
| Search in the space | 69 to 107 | 117 | 73 to 112 | 117 |
| Search, two words | 74 to 99 | 110 | 72 to 98 | 106 |

From the click in the tree until the other page shows: 126 to 176 with the tree closed, 164 to 198 with every branch open. First view: 0.4 to 1.0 s, and 1.0 s with every branch open.
**Not reached for certain:** with the tree closed every page is below 100 ms. Search was at 103 and 107 in two of four runs, and with every branch open pages reach 114. While large imports ran in the background, pages took 110 to 165. It was not measured with a release build.
Found on the way and corrected: only the 200 branches opened last were kept, so in a large tree the upper ones went first and took everything below along. Now the tree is read from the top along the opened branches. The tree shows at most 2,000 pages at once; beyond that the deepest open branches come when they are opened.

| Import and export | Time |
| --- | --- |
| Import of 2,000 Markdown pages, 100 with a picture | 65 s |
| Import of 1,500 pages from 113 MB of XML | 158 s in the only run that was timed to its end, 30 s of it a pause after one step that used too much computing time. The step was repeated and nothing was lost. It did not happen in three later runs, the cause is not known |
| Export of 2,000 pages, web pages or Markdown | 14.5 s |

The work runs in steps in the background, the page shows how far it is by itself and can be left.

## 5. Looks

Every screen was looked at in pictures: start, spaces, all pages, page, editor, history, search, trash, settings. Import, its result, taking it back, its failure and export at 1440 light, 768 dark, 375 light and 375 dark in German; templates at 1440 light, 768 dark and 375 dark in German.

| | Light | Dark |
| --- | --- | --- |
| 1440 | all | all, German |
| 768 | all | all, German |
| 375 | all | all, German |

States: empty (trash, new page, templates), missing page, lost connection while writing and publishing, slow connection (the page before stays until the next one is there).

Accessibility: axe-core (WCAG 2.1 A and AA) finds nothing on start, spaces, all pages, page, editor, history, search, trash, export and the result of an import at 1440 light. The first 45 stops of Tab on each of them all have a name, but for the divider of the side column, which belongs to a.cloud. Not tried with a real screen reader.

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
| 6. Texts, news | done | all texts read again, 20 taken out, 13 rewritten; the overview shows twelve changes of others with "New" or "Changed" since the own last visit. `the_overview_shows_what_others_changed_since_the_last_visit_and_nothing_else` |
| 7. Speed of a page | done | 81 to 40 ms, section 4 |

Fourth review (2026-12-23), point by point:

| Point | State | Proof |
| --- | --- | --- |
| 1. Comments at a passage | prepared | a comment keeps its words and its block, the page gets both back. Left for the day the element arrives: hand `passages` to `RichText`, take the choice of words out of the panel |
| 2. Ticking while reading | prepared | `PUT /pages/{id}/tick` with version, number of the item and state; who ticked what is kept in a table of its own. Left: connect `onCheck` |
| 3. Link while typing `[[` | prepared | `GET /find/pages?q=` answers with title and space in 37 ms (middle of 15, up to 61), the dialog uses it already. Left: connect `onPagesearch` |
| 4. Writing together | planned | section 8 |
| 5. Share with everyone, search, `db::attempt` | waits | CR 1 and 7 |
| 6. Overview | done | section 1, *Finding* |
| 7. Templates | done | twelve, with a preview |
| 8. Import and export | done, without a real export | section 1, *Spaces and rights* |
| 9. Large | measured | section 4; search is at the limit |

## 7. Verdict

Not finished. All functions of the former app but PDF and Word work. What is open with weight 3 waits for the platform: writing together, comments from the selection, notifications in spaces open to everyone.

## 8. Plan: writing together

**Today** every person has a draft of their own per page. Others see that someone has one, not what it says. Whoever publishes second is shown the changes first.

**Then** a page has one draft, shared by all who may edit it.

| Question | Answer |
| --- | --- |
| Who gets into the session? | Whoever may edit the page: the role *edit* in the space and in every restriction on editing that holds for the page. Losing the right ends the session at once. |
| What is stored? | One row per page: title, last state of the text, version it started from, time, planned time and who planned it. Beside it who wrote in it since the last version. The row is written from the session every few seconds and when the last person leaves, so publishing, the preview and the export never need an open editor. |
| New pages | A page that was never published stays visible to its owner only, as now. Its session has one person. |
| Who may publish? | Anyone who may edit. The state of the session at that moment becomes the version; the others keep writing, on top of it. |
| Whose version is it? | Everyone's who wrote since the last one. History, "last edited by" and the overview name them all, the one who published first. A page counts as changed by others if someone else wrote in it. |
| Notifications | One, as now, in the name of the one who published. Mentions count from the last version, so nobody hears of a mention while it is typed. |
| Discard | Takes away the work of others too. The question names them. It is offered to anyone who may edit, and what was thrown away can be brought back for a day. |
| Planned publishing | One plan per page, shown to all. The right of the one who planned is checked when it is due, as now. |
| Restoring a version, ticking, importing | Change the published text. Without a session nothing is new. With an open one the restored text or the tick goes into the session as a change, otherwise the next publishing would undo it. |
| Lost connection | The own changes stay in the browser and come together after it returns. The question "Someone published a newer version" is no longer needed. |
| Drafts that exist on that day | The newest draft of a page that starts from its current version becomes the shared one. All others stay as "old drafts", readable for their author, who can copy from them. No text is lost. |
| Undo of the change | The old table stays for one version of the plugin. |

**Order:** (1) table for the shared draft and its writers, versions with several authors, both working without a session; (2) take over the drafts; (3) switch the editor to `session`; (4) remove the hint "someone else is writing" and the question about newer versions.

**Tests before switching on:** two people write at once and both texts are in the version; one publishes while the other writes; a right is taken away in the middle; a restored version under an open session; a restart of the server in the middle; drafts from before are taken over.

**What the platform has to answer first:** a wiki page is not a registered resource, its rights come from the space *and* its restrictions. A session therefore needs several things it is about, as notifications and search entries have (CR 9). Registering every page as a resource would be the other way: 10,000 pages would mean 10,000 registered things.
