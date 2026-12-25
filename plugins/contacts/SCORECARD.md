# Score card: Contacts against Google Contacts

State of 2026-12-25, SDK 8abe0cf (0.93.1), a.cloud 335dd949, version 0.3.7; what was walked on this pair stands under "On 0.93.1"; what was walked on 0.3.0 stands under "The round before the release". 0.3.1 only changes which day a birthday belongs to, 0.3.2 keeps a note that was begun when the page is loaded anew, 0.3.3 gives a visit that did not arrive its words, `a visit that did not arrive says so in words, never with its code`. A B without a name of a server was on efc3b144 and the kit 0.86.0. On 805397b1 were walked again: every page at 1440 light English and 375 dark German, and the menus on a phone. On 52ea6e80: list, card, form and address books in the same two ways, two people sharing a book with the script that speaks as a phone (33 steps, all right), and the reports of a second app. The yardstick is Google Contacts on the web, the real product, as its public documentation describes it. A row counts only with a test (`tests/…`, `src/…`, `page/…`) or a use in the browser on a real server (**B**). Weight: 3 daily, 2 weekly, 1 seldom.

The number in brackets is the help page, `https://support.google.com/contacts/answer/<number>`. Rows with *(known)* have no help page that says it; there the verdict rests on general knowledge of the product. Google Contacts itself was not operated for this comparison, so its seconds are not measurable here.

**43 functions: 14 better, 26 equal, 1 worse, 2 missing.** Not finished: the worse and missing rows below stay open.

## Function by function

### Find and read

| Function | Weight | Ours | Proof, and what is missing |
| --- | --- | --- | --- |
| List of all contacts, sorted, with columns *(known)* | 3 | equal | `the_list_is_sorted_by_first_or_last_name_with_stars_on_top`, B. The list has pages of 100 with a jump to a letter; Google loads more while scrolling |
| Choose the columns and their order *(known)* | 1 | equal | `a_contact_is_sorted_as_it_is_filed_and_columns_keep_their_order`, B: birthday and city included, order by dragging or the menu of a line |
| Actions of a row: star, edit, delete under the pointer [7280886] | 3 | equal | B: they appear under the pointer and with the keyboard, a set star stays; on a phone they are behind one button in the row, each used there (star, edit, delete, undo) |
| Search by name, address, number while typing, key `/` [6174430] | 3 | better | `search_finds_every_field_without_accents_and_numbers_as_typed`, B: also in notes, dates, own fields and labels, without accents, a number in any spelling. What is not found is created from the same words |
| Open a contact, read every field | 3 | equal | B, `every way to reach a person is a link and can be copied`: photo or initials large beside the name, below them Email, Call, Message, Chat and Map as buttons, as many as the contact has ways. They carry words and no icons, there they are round with an icon and a word |
| Write a mail, call, message, open the map from the contact | 3 | equal | `the page of a person offers the ways to reach them`, B: mail, call, short message to a mobile number, messenger and map. A mail opens in the program for mail of the device |
| Mail or call from the list | 2 | equal | `the list shows faces and leads to a mail and a call, the navigation counts`, B: one click on the address or the number, the list stays where it is. On a phone the columns are hidden, there it takes the page of the contact |
| Copy an address or a number *(known)* | 2 | equal | `every way to reach a person is a link and can be copied`, B: a button beside every address and number, clipboard read back |
| Star, starred on top *(known)* | 2 | equal | `the_list_is_sorted_…`, B |
| Frequently contacted [6174430] | 2 | equal | `who_one_writes_to_is_frequent_or_another_contact`, `a_name_once_known_stays_and_the_most_written_to_come_first`, B with the real Mail app (below, "With Mail and Calendar"). Google also counts other apps |
| Recent mails and meetings with a person *(known)* | 2 | missing | Both left the page: Mail and Calendar call this app for suggestions and birthdays, and the platform refuses apps that call each other. They come back through a slot (core request 5). The code that read the calendar is in 49da681, `src/meetings.rs` |
| Birthday with age, on the home page of the day [13748346, calendar] | 2 | equal | The age stands on the page of the contact (B). On the home page the birthdays of today stand with the age and lead to the contact and back, 1440 English and 375 German (B, 0.93.1), `the_page_of_the_day_is_told_who_has_a_birthday`, for the day at the place of the person, `the_day_is_the_one_at_the_place_of_the_person` (off by one only east of UTC+13 and west of UTC-10, the platform does not say the zone). Other apps can ask, `birthdays_are_on_the_home_page_and_for_other_plugins` |
| Print [6174430] | 1 | equal | `what_is_printed_is_what_the_list_shows_in_its_order`, `chosen_people_are_printed_in_the_order_given_and_foreign_ones_never`, B: the list, a search, a label, selected people or one contact on white paper without navigation, no contact cut by the end of a page; up to 5,000, ready after 3.5 s with 10,000 contacts. In B the last step was replaced: the call to print was seen, and the paper written as PDF (80 contacts, 6 pages A4). A real printer not |

### Write

| Function | Weight | Ours | Proof, and what is missing |
| --- | --- | --- | --- |
| Create a contact [1069522] | 3 | better | `a_contact_is_made_shown_changed_and_deleted`, B: one click less, and "Save and create another" |
| Create several at once [1069522] | 2 | better | `many_people_are_written_down_at_once`, B: one line each; name, address, number and company are recognised in any order, with a preview |
| Change a contact [7280886] | 3 | equal | `editing sends only what changed…`, B. When two people change the same contact, both changes stay; only the same field asks. The help pages of Google say nothing about it |
| Write a note [15147365] | 3 | better | B: on the page of the contact, without the form. A note that was begun is there again after the page was loaded anew, `a note that was begun is there again after the page was loaded anew, on its own contact only`. An update of the app in the moment of writing still takes the letters that follow, on this pair; `core-fix/writing` mends it, B: 280 words across an update, none lost |
| All fields: prefix, middle, suffix, phonetic, nickname, file as, company, title, department, addresses, birthday, dates, relations, websites, own fields, notes [15147365] | 3 | equal | `a_new_card_holds_every_field`, `a_contact_is_sorted_as_it_is_filed_…`, B. In addition messengers with their link. |
| Several values with a label, also an own label [15147365] | 3 | equal | the same |
| Photo: choose, drop, paste, move, enlarge *(known)* | 2 | equal | `a_photo_is_kept_shown_and_removed`, B, with the keyboard too. The list, the merge suggestions and the frequently contacted show it too, `a_photo_is_kept_shown_and_removed` |
| Up to 500 fields and 1,024 characters each [148779] | 1 | equal | `a_field_holds_1024_signs_of_every_script`, `a_card_of_a_phone_is_kept_however_long_its_lines_are`, `… stands however long the values are` for every page, `five_hundred_values_of_a_kind_are_kept_and_one_more_is_refused`, `five hundred values of a kind stand in the form in parts…`, B: 1,024 characters of any script; 500 values of each kind, in the form 50 at a time. What is longer on a phone stays as it is, is shown cut, and stops neither the sync nor a page |

### Order

| Function | Weight | Ours | Proof, and what is missing |
| --- | --- | --- | --- |
| Create, rename, delete a label [30970] | 2 | equal | `labels_are_made_given_renamed_and_deleted`, `a_label_can_take_its_contacts_with_it`, B |
| Label one or many contacts [30970] | 2 | better | the same, B: on the page of the contact without the form, and for many with a new label in the same panel |
| Mail to everyone with a label [30970] | 2 | equal | `a_label_gives_the_addresses_of_its_contacts_only`, `a mail to many hides the addresses…`, B: for a label or the chosen ones, as blind copies. Above about 60 addresses they are copied, a link cannot hold more |
| Number of contacts at each label *(known)* | 1 | equal | `the list shows faces and leads to a mail and a call, the navigation counts`, B: beside each label and address book. An empty label has no number, 10,000 stand as "10K" |
| Choose several, choose all [6174430] | 3 | equal | B: with shift for a range, also all of a search over all pages |
| Several address books, move and copy between them | 1 | better | `contacts_move_between_books_and_back`, B. Google has one book for each account |

### Duplicates

| Function | Weight | Ours | Proof, and what is missing |
| --- | --- | --- | --- |
| Suggestions, merge one, merge all [7078226] | 2 | better | `duplicates_are_suggested_and_merged_without_loss`, B: each says why, shows the result before, and can be put aside. People who share only a number are not suggested, `people_who_share_a_telephone_are_not_taken_for_one`; one address with two names carries a warning and is left out of "Merge all", `one_address_with_two_names_is_suggested_but_never_merged_unseen` |
| Merge chosen contacts [7078226] | 2 | better | `chosen_contacts_are_merged_with_the_chosen_name`, B: where they differ, one chooses |
| Take a merge back | 2 | better | B: one click or `z`. In Google only by taking all contacts back to an earlier time [7078226] |
| Suggestions to add missing details *(known)* | 1 | equal | `an_address_missing_at_a_saved_contact_is_suggested_added_and_dismissed`, `a_number_under_a_mail_of_a_person_is_suggested_added_and_dismissed`, B: a mail address one wrote to, and the telephone numbers under a mail of the person (`heard`, told by a mail app), each with one click. Google also knows jobs and pictures from profiles, which do not exist here |

### Bring along, take along

| Function | Weight | Ours | Proof, and what is missing |
| --- | --- | --- | --- |
| Import vCard and CSV [15147365] | 2 | better | `a_file_of_cards_is_taken_once_with_a_report`, `german_columns_and_semicolons_are_understood`, B: 10,000 at once (Google: 3,000), existing ones are skipped, a report names what failed, one click takes it back. Odd files, `src/exchange/odd_tests.rs`: see "Odd files" |
| Export as Google CSV, Outlook CSV, vCard: all, a label, the chosen [7199294] | 2 | equal | `what_was_exported_for_google_comes_back_the_same`, `a_large_export_is_made_in_steps_and_loses_nothing`, B |
| Sync with phones and computers [2753077] | 3 | equal | CardDAV of this app, walked on a real server by a script that speaks as a phone (33 steps, two people); no real phone yet. `what_a_phone_changes_is_there_at_the_next_visit`, `a_card_is_written_as_it_was_read`: unknown lines of a phone are kept |

### Go back

| Function | Weight | Ours | Proof, and what is missing |
| --- | --- | --- | --- |
| Bin for 30 days, restore, delete for good [7280886] | 2 | better | `the_bin_also_holds_what_a_phone_deleted`, `the_bin_can_be_emptied`, B: also for what a phone deleted |
| Undo the last action [6174430] | 3 | better | `the_last_action_can_be_taken_back`, B: `z` works after every action, and any older action of 30 days alone |
| Return to a time in the last 30 days [7280886] | 1 | equal | `everything_can_go_back_to_an_earlier_time`, B. What somebody created later stays here; there it disappears |
| History of one contact [7280886] | 1 | better | `a_contact_has_its_own_history`, B: who changed what, each version can be brought back |

### Together

| Function | Weight | Ours | Proof, and what is missing |
| --- | --- | --- | --- |
| Give others access to the contacts [2590392] | 2 | better | `an_editor_changes_and_a_revoked_right_ends_at_once`, B with two people. What one changes stands on the open page of the other after about 260 ms, without a reload, `open_pages_follow_the_changes_of_others`. Sharing goes by keyboard alone. For everyone, not only paid accounts; per address book; read, edit or manage; also for groups. Google: all or nothing, up to 25 people of the same domain |
| Directory of the organisation [9310345, a/users] | 2 | missing | the directory of a.cloud has names only (core request 6) |
| "Other contacts": who one has written to [1069522] | 2 | equal | `who_one_writes_to_is_frequent_or_another_contact`, B with the real Mail app: one click saves, several at once too. Somebody without a name is shown by the name they would be saved under, `who_has_no_name_yet_is_shown_by_the_name_they_would_be_saved_under`. Newsletters do not get in, because only sent mail counts |
| Block or hide a contact *(known)* | 1 | worse | hiding: `a_hidden_contact_leaves_the_list_of_one_person_only`, B: hidden for oneself, also in a shared address book, search still finds it. Blocking belongs to mail and telephone |

### Keys

| Function | Weight | Ours | Proof, and what is missing |
| --- | --- | --- | --- |
| `/`, `j` `k`, `x`, `a`, open, save with `mod+enter`, `z`, Escape, list with `?` [6174430] | 2 | equal | B. The arrow keys do not move in the list, `j` and `k` do. In addition `c`, `e`, `s`, `g c`, `g s`, `g m`, `g b` |

## Clearly better

1. **Every single action can be taken back**, with one key, for 30 days, also what a phone did. Google knows only "all contacts back to a time".
2. **Shared address books** with rights for people and groups, for everybody; who changed what stands in the history.
3. **Merging** shows the result before, lets one choose where contacts differ, says why it suggests, and can be undone.
4. **Import** of 10,000 contacts in one file, without doubles, with a report, undone with one click.
5. **Notes and labels** are written on the page of the contact, without opening a form.

## Steps of the main tasks

Clicks without typing. Google: counted from its help pages, not operated. Ours: counted in the browser; the time is from the first click until the result stands, 80 contacts, measured by a script that types at once.

| Task | Google | Ours | Ours, ms |
| --- | --- | --- | --- |
| Create a contact | 3 | 2 | 538 |
| Find and open | search and 1 | search and 1 | 498 |
| Change a field | 2 | 2 | 551 |
| Write a note | 2 | 1 | 446 |
| Label two chosen contacts | 5 | 5 | 711 |
| Star | 1 | 1 | 244 |
| Delete | 3 to 4 | 1 | 434, undo included |
| Merge a suggestion | 2 | 2 | 235 |
| Take a merge back | 4 | 1 | 279 |
| Import a file | 3 | 3 | 966 |
| Export | 3 | 3 to 4 | 288 |

The seconds of Google are not measurable here.

## The round before the release

**Two people, in the browser (B), one at 1440 light English, the other at 1440 light and 375 dark German.** Five faults were found and mended:

1. The field to share a book did not know the arrows or `Enter`. It is the field for people of the kit now, `a book is shared with who is suggested, never with a typed name`.
2. Open pages did not follow what another person did. Now list, contact, history, bin and address books do, also after a phone wrote. A form is never loaded over, `what_is_being_written_is_never_loaded_over`; chosen rows stay chosen.
3. A note begun while somebody else writes one asks which to keep, `a note begun before somebody else wrote is never saved over theirs`.
4. A contact that was deleted, moved or is no longer shared ended on the bare error page of the server, without a way back. Now the app says so and leads back, also for an old link; it says the same for a contact that never was yours. The page of a reader changes in the moment the right is taken away, `who_loses_the_right_or_the_contact_is_told_at_once`.
5. "Frequently contacted" and "Other contacts" stood in an empty cloud without a mail app. They appear with the first person one wrote to, `who one writes to has a place only once there is somebody`.

Also walked: other contacts saved, printing (94 contacts, two chosen, a label on a phone), the arrow back to the label one came from, a contact with 130 addresses changed on its second part, all keys.

**A fresh cloud (B).** Only this app, no mail server, no data: 13 pages at 1440 light English and 375 dark German each say what to do; the first offers "New contact" and "Import".

**An update (B).** Version de4776c1 with 80 contacts, history, bin and a shared book, then this one over it: no table lost or changed a row, a form that was open kept what was typed and saved it, an open list and contact went on. The same with 49,804 contacts from before migration 0008.

**Speed with 49,804 contacts.** Middle and slow of 12, in ms, in the quick build. What took over 200 was mended:

| | Before | After |
| --- | --- | --- |
| Bin | 386 / 443 | 40 / 42 |
| Search one letter | 179 / 271 | 117 / 159 |

The others: list 59/61, page 60 of it 69/73, search a name 75/90, a number 72/79, a label 112/126, open 37/40, form 39/40, history 103/116, frequently contacted 76/85, create 107/121, change 86/91, star 102/111, label 100 at once 156/159, delete 130/140, merge two 125/133. Telling the open pages of others is in these numbers. Merge suggestions 163/206: one pass over 100,000 keys at every visit, left as it is.

## Speed with much data, the numbers before the core gets faster

2026-12-25, version 0.3.7, a.cloud 335dd949, SDK 8abe0cf, release builds of both, PostgreSQL 17, everything on one machine with 4 cores. **20,120 invented contacts**, some 1,700 of them doubles, 60,400 keys, 10 labels. Middle and slowest of 20, in ms. "Server" is the answer to an opening, over HTTP; "seen" is a full load in Chromium until the heading of the page stands there, with the files of a.cloud in the cache. KB and calls are of one such load; of the calls about 25 are files from the cache. Queries are those of the answer alone, without what the server does by itself meanwhile; "ours" are the ones of this app.

| Page | Server, 1440 | Seen, 1440 | Server, 375 | Seen, 375 | KB | Calls | Queries | of them ours | ours, ms |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| List | 63 / 98 | 549 / 688 | 61 / 70 | 516 / 639 | 12 | 34 | 71 | 11 | 2.2 |
| List, page 150 | 96 / 152 | 594 / 765 | 103 / 202 | 609 / 746 | 12 | 34 | 73 | 11 | 44.9 |
| Search "ada" | 63 / 83 | 566 / 688 | 70 / 87 | 578 / 744 | 11 | 34 | 53 | 7 | 27.7 |
| Search a number | 67 / 82 | 417 / 662 | 74 / 111 | 414 / 550 | 10 | 34 | 55 | 7 | 24.0 |
| Label | 73 / 110 | 521 / 721 | 68 / 79 | 459 / 780 | 11 | 34 | 54 | 7 | 41.0 |
| Starred | 46 / 73 | 479 / 696 | 50 / 63 | 468 / 610 | 10 | 34 | 64 | 9 | 1.3 |
| Contact | 47 / 63 | 437 / 632 | 52 / 61 | 441 / 555 | 12 | 35 | 65 | 11 | 1.4 |
| Form | 46 / 59 | 410 / 959 | 54 / 60 | 501 / 762 | 10 | 33 | 66 | 11 | 1.3 |
| Merge suggestions | 135 / 154 | 530 / 656 | 169 / 189 | 701 / 1395 | 12 | 33 | 73 | 13 | 21.2 |
| History | 99 / 144 | 515 / 688 | 118 / 182 | 686 / 1072 | 12 | 34 | 58 | 7 | 56.0 |
| Bin | 44 / 60 | 383 / 612 | 50 / 55 | 536 / 1707 | 10 | 34 | 58 | 7 | 1.1 |
| Frequently contacted | 47 / 87 | 392 / 605 | 55 / 74 | 488 / 1468 | 10 | 33 | 61 | 9 | 1.1 |
| Address books | 46 / 66 | 366 / 606 | 48 / 70 | 465 / 598 | 10 | 34 | 71 | 6 | 0.8 |
| Import and export | 39 / 46 | 381 / 534 | 38 / 51 | 468 / 1598 | 10 | 33 | 50 | 6 | 0.8 |

The very first load with an empty cache: 718 KB, 32 calls, 0.7 to 1.0 s until it is seen.

| Saving, 20 each | Middle | Slowest | | Middle | Slowest |
| --- | --- | --- | --- | --- | --- |
| Create | 88 | 135 | Label 100 at once | 170 | 212 |
| Change | 80 | 152 | Delete one | 104 | 128 |
| Star | 83 | 117 | New label | 16 | 49 |
| Label one | 81 | 129 | Merge two | 98 | 137 |

Import of 10,000 more: 19 s, in steps with progress.

**Mended at once: merge suggestions,** 258 / 346 before on this server, 135 / 154 now. The app compared all 60,400 keys at every visit; now it remembers at writing which keys two contacts share (`card_key.twin`, migration 0010, run here over the 20,000), `a_double_is_found_however_the_two_came_to_share_something`. With more than 5,000 shared keys equal mail addresses and names now come before equal numbers. Two limits: when two devices write the same address in the same moment, the suggestion can appear only after the next change of one of them; and with 30,120 contacts of which 10,000 share the last seven digits with somebody else, which only invented data does, the page takes 232 to 288.

**What is left is not ours.** Of 71 queries for the list 11 are of this app and take 2 ms; see CORE-REQUESTS 13.

## Speed with 10,000 contacts

Release build, PostgreSQL 17, all on one machine with 4 shared cores, through HTTP from the browser on the same machine: 12 requests each, middle and second slowest, in ms. 3,000 invented mails. On the machine of the lead session the same list took 43 ms.

| Page | Middle | Slow | Action | Middle | Slow |
| --- | --- | --- | --- | --- | --- |
| List, first page | 80 | 86 | Create | 64 | 70 |
| List, page 60 | 75 | 80 | Change | 65 | 67 |
| Search one letter | 63 | 66 | Star | 76 | 82 |
| Search a name | 46 | 50 | Label one | 76 | 79 |
| Search a number | 40 | 48 | Delete one | 61 | 67 |
| A label | 55 | 58 | New label | 16 | 17 |
| Open a contact | 42 | 44 | Merge two | 77 | 85 |
| Form | 44 | 45 | **Label 100 at once** | **317** | **332** |
| Frequently contacted | 65 | 72 | | | |
| Other contacts | 61 | 69 | | | |
| **Merge suggestions** | 99 | **106** | | | |
| History | 63 | 67 | | | |
| Bin | 40 | 45 | | | |

Two reach or pass 100 ms. Merge suggestions compare 32,540 keys at every visit. Labelling 100 contacts writes 100 cards; since SDK d71ddcb it no longer reads them first, which saved little: 304/317 ms with 33,507 contacts. Import of 10,000: 65 s, in steps with progress. Export of 10,001 as CSV: 4 s.

## Checked

`xtask verify --rules plugin`, clippy with the lints of a.cloud, `acloud-plugin check`, `test` (167 tests against PostgreSQL 17) and `build` are green, 69 page tests too. Two people were tried on a real server, a right taken away in between. Pictures looked at: list, contact, form, history, bin, books and merging in 1440, 768 and 375, light and dark, in English and German; the mail pages too, not in every combination.

Still open: a run with a real screen reader. What follows was read from the accessibility tree and the live regions of Chromium.

**On 0.93.1 (B, a.cloud 335dd949, 20,000 invented contacts, two people).** Nothing broke. Eight pages at 1440 light English and 375 dark German; new, edit, note, delete, undo, search, merge, restore; a book shared to read, then to edit, taken back, shared with everyone, each right tried; a change of one person appears at the other without loading; the script that speaks as a phone, all right, also after a right was taken away. The app updated while 251 words were typed into a note: every word there, the cursor stayed. Back on a phone leads from a contact to the list and on to the home page, and from the home page's birthday back to it. The keyboard still loses its place after a choice, that is `core-fix/spoken`, not in this pair.

**The walk with the keyboard alone (B, 0.3.4).** New contact, rows added and taken away, a kind chosen, save, edit, cancel, star, note, delete with its question, undo, search, compare, merge, put aside, restore. In this app mended: a new row takes the cursor, "Remove" names the value, the question before deleting is a window with title and text, "More fields" no longer opens again by itself, `page/spoken.test.ts`. Five pages at 375 in German walked too, axe finds nothing. For the core the focus after a choice, after a deleted row and what is said of a new page lie in `core-fix/spoken`, and only with it does the whole walk keep its place; on this pair it does not yet. Not tried: Firefox and Safari.

**Odd files (0.3.4).** Invented files, read by tests and five of them in the browser: vCard 2.1 with quoted-printable, bare kinds and pictures; a mark before the first card, which lost that card silently; a card cut off, which was lost silently; line ends inside a note; a letter cut in two by a line; one card or row in an old encoding, which spoiled a hundred others; `sep=;`, `="0170"` and UTF-16 without a mark; the columns of Thunderbird; a card of a Mac with its own labels, dates, relations and a birthday without a year; the old and the new table of Google (0.3.5). A card that is right stays as it was to the letter, `a_card_that_is_right_stays_as_it_was_to_the_letter`. The files are written after the formats as they are documented, none came from a real export.

**Merge suggestions with 20,000 more contacts (B, 0.3.4).** 20,109 contacts, some 2,000 of them sharing a mail address and a number: 280 to 327 ms, slowest 390. Not compared with 0.3.3 on the same data; the names of all candidates are read as well now.

**Large amounts.** One call has a budget of work, and pictures use it up. Until this check the first visit with 10,000 contacts answered with an error page, an import with 150 pictures of 47 KB stopped, and a label for 100 contacts with pictures failed. Now the first visit, import, export and every action on many contacts do what fits and go on by themselves under the same step, so one undo takes all of it back (`a_large_selection_goes_on_until_all_is_done_and_is_undone_at_once`, `a_file_is_read_in_pieces_and_large_pictures_are_no_obstacle`, `a_long_table_is_read_in_pieces`). B, on a real server:

| What | Time | Calls |
| --- | --- | --- |
| First visit with 10,000 contacts, first page | 0.9 s | reads on in 7 |
| Label for 390 contacts with pictures | 11.3 s | 8 |
| Label for 1,000 contacts without | 3.6 s | 2 |
| Undo of a label on 1,000 contacts | 4.6 s, before 13.7 s | 2 |
| Import of 390 pictures, 24 MB | about 15 s | 10 |
| Export of 9,507 contacts with 530 pictures, 37 MB | 17.9 s | 16 |

A table of 24,000 rows was read to the end, 24,000 created and none failed, about 1,000 rows in 5 s, going on after it was closed at row 5,800. With 33,507 contacts afterwards (middle/slow): the list 129/152 ms, page 200 of it 120/123, search 73/78, a label 81/86, merge suggestions 156/167. The goal of 100 ms is for 10,000 contacts, where the list needs 80. On server 9628b4f1 with the same 33,507 contacts: the list 110/140 ms, search 55/64, merge suggestions 144/216, a contact 44/47, export of all as vCard with 530 pictures 32 s. On server 7d7c1397: the list 110/121 ms, search 52/57, merge suggestions 151/181, a contact 44/48; the history with 33,365 changes went from 131/141 to 65/67, it sorted all of them to count each action. The loading state was looked at in 1440 light, 768 dark and 375 light.

**Odd contacts (B, invented).** A file with 500 addresses and 300 labels at one contact, control characters, text written from right to left, a name of one letter with 300 accents, HTML and `javascript:` as values, labels such as `%2F` and `?x=1&y`, a birthday `0000-13-45`: every one is taken, opened, shown in the form and found; HTML is shown as text and `javascript:` is no link. Two faults were mended: the form stopped above about 800 values, and a number without digits was a link to nothing.

**Without a connection.** Saving a new contact and starring (B, network cut in the browser) and writing a note (test) say "No connection. Try again.", and what was typed stays. Before this check the form said "saved" and emptied itself although nothing had arrived; tests `without a connection nothing typed is lost…`, `a note that could not be saved…`, `a right that is gone is named`. An import whose connection breaks stops, says so, and "Continue" finished it with 300 of 300 and nothing twice.

**Nothing typed is lost (B).** A form left without saving is offered on every other page and comes back as it was, also after a reload (a new photo only without one); Cancel, Save and Discard forget it. Two forms open at once each keep their own words. A note changed in two windows keeps both versions until one is chosen. `what was typed into a form and not saved comes back to its own contact only`, `a note two people changed keeps my words, shows theirs and asks`.

**Barriers, looked for by axe-core 4 (B).** 13 pages at 1440 light English and 375 dark German: nothing in this app is left, and on server f8849ccf nothing at all. Two suggestions to merge had the same name, now each names its person. What is said aloud was listened to in the browser: errors, undone, and all messages are; a deletion, a star and the number of hits are not (request 8). The focus stays on a button that was pressed as long as its row stays.

**The first things that disappoint a person who comes from Google Contacts.** Walked through on server 5aec211c:

1. Save scrolled away on a long form. Now it stays in the head of the page, as do star, Edit and the menu of a contact.
2. Three buttons stood in each row. Now only a set star does.
3. No arrow led from a contact back to the list. Now one does, and the list comes back with its search and its page.
4. No short message to a mobile number. Now there is one.
5. The hints above merging, history and bin were squeezed on a phone, beside their button. Now they have the whole line.
6. Email, Call and Message were 22 pixels high. Now they are buttons under the name.
7. Recent mails are not on the page of the contact (request 5).
8. The list has pages and does not go on by itself while scrolling (request 8).
9. Undo stands in a line at the top and not at the lower edge (question in `STATUS.md`).
10. Colleagues have no page of their own with address and number (request 6).
11. On a phone "New contact" was a plus sign in the bar at the top. Now it is a round button at the lower right.
12. Two search fields stood above each other. Now there is one, in the bar, on every page of the app, and the list begins right below its title.

**Reading only (B, server 5aec211c).** A second person with the right to read opens a contact from the list, at 1440 and 375: no star, no Edit, no Delete in the head, no buttons in the rows, `e` does nothing, the address of the form shows the contact and not the form. The number in the address bar belongs to one person; to hand a contact on there is "Copy link", which works for everybody who may see it.

**Labels** stand in the order people count in, "Team 2" before "Team 10", accents beside their letter (`labels_stand_in_the_order_people_count_in`).

**Several actions at the same time (B, server f8849ccf).** Four stars set within one moment, then taken away: all eight arrive and are shown. Each keeps its own step in the history, because the note is written together with the change. A star, two labels and a new job title sent for one contact in the same moment: before, one or two of the four were refused as "changed by someone else"; now all four arrive, four runs out of four. Six contacts created, labelled and deleted at once: the numbers beside the labels and the history are right. The form of a contact saved while a star and two labels are set on the same contact in the same moment: all four arrive, 10 of 10 runs (B, server 73fdd82f; before, the form tried again only once and was now and then refused). The rules of 24 December, 09:00: no `IN (SELECT … jsonb_array_elements_text)` in `src`, no `autoFocus` inside a dialog. A dialog closed by Escape gives the focus back to its button (B), opened from a menu to the page (request 8). A double click on Save, Delete, Undo or Merge, and `mod+enter` pressed twice, act once (B). A single `Enter` in a field does not save, `mod+enter` does. Files are read in pieces of at most 512 KiB.

**One bar, one search field (B, server 73fdd82f).** At 1440 light English and 375 dark German: the list follows while one types, also within a label; on every other page `Enter` leads to all contacts found. The words stand in the address and in the title, so back and reload keep them. Letters, view and the menu of a label stand in the head, and while contacts are chosen the head shows how many and what can be done with them, so nothing in the list moves (`the field of the bar searches within the list…`, `on every other page the field leads to all contacts…`).

**Meetings with a person** were shown until 49da681 and are gone since, see the table.

**Own address books, out of the core.** Tables `address_book`, `card`, `gone`; rights are those of the platform. `tests/shelf.rs`: `a_person_starts_with_one_address_book_of_their_own`, `what_changed_since_is_told_once_and_what_is_gone_too`, `a_first_round_in_pages_misses_nothing_that_goes_meanwhile`, `traces_end_after_ninety_days_and_old_places_start_again`, `a_card_somebody_else_changed_is_not_written_over`, `a_card_with_a_large_photo_comes_back_byte_for_byte` (600 KB), `a_card_moves_to_another_book_and_leaves_a_trace`, `two_writers_and_a_reader_in_between_lose_no_change`. On a real server two people went through sharing to read, to edit, with everyone, leaving and deleting.

**CardDAV, as plain code (`src/dav`).** Bytes in, bytes out, tested without a network, with dialogues in the form a phone, an Android sync app and a mail program send them, `tests/dav/`: `an_iphone_finds_its_book_writes_a_group_and_syncs`, `an_android_sync_app_makes_a_book_and_reads_it_in_parts`, `a_mail_program_reads_everything_at_once_and_searches`, `what_the_app_writes_reaches_a_phone_and_back`, `a_stale_phone_writes_nothing_over`, `a_shared_book_shows_no_private_card_and_keeps_to_its_right`, `two_phones_write_while_a_third_syncs_and_loses_nothing`, `a_long_first_round_in_parts_misses_nothing`, `hostile_questions_are_refused` and more. Every one of them goes through `#[acloud::serve]`.

**A phone on a real server (B, a.cloud efc3b144 unchanged, 33 steps, all right).** A script asks as a phone does, with app passwords of two people: finds the server through `/.well-known/carddav`, its principal and its books; makes, changes and reads a card, byte for byte, also with a picture of 600 KB; a stale change is refused (412); a sync tells what is new and what is gone. The password of the account and no password get 401, the name of somebody else in the path 404. What the phone wrote is in the app at once. A shared book: read only (403 for writing), then with writing, a private card never shows, a card made private is told as gone, and a right taken away ends at once. A real phone was not at hand.

**One card, one place.** No second copy: the vCard stands in the same row as what the list shows. `a_contact_made_private_on_a_phone_leaves_the_others_and_comes_back`, `stored_counts_follow_every_change`. One counter for each book: `fifty_people_write_in_fifty_books_and_nobody_waits_for_another_book`. A card that arrives as a file: `a_card_the_server_took_for_a_file_is_stored_and_a_huge_one_is_refused`. An answer over 1 MB: `a_large_answer_is_kept_for_the_phone_and_given_back_after_an_hour`.

**49,800 contacts (B, a.cloud efc3b144, invented).** The query of the list takes PostgreSQL 1.4 ms (21 before), the whole page 57 ms, page 200 85, page 400 131, search 84, merge 164, history 79. A phone: first sync of all 1.4 s, sync of what is new 16 ms, 200 cards with text 35 ms, all with text 2.7 s (26 MB).

**With Mail and Calendar (B, the real apps together).** Server 5f1b2d60, SDK 7577993, Mail 1a98ea30, Calendar 80b11eb2, 80 invented contacts, two people. In Mail three letters bring the people of Contacts under "To". A mail that arrived puts its receiver into "Other contacts"; one that was not delivered does not. Saved from there, the person stands under "Frequently contacted" and comes first in Mail. Their answer with a number in the signature brings this number to their page, to add with one click. The guests of an event in Calendar are suggested from Contacts, the one written to most first. Mail tells Contacts about 3 seconds after the person has it open, not at the moment of sending.

**Suggestions (B, server 52ea6e80, a second app that asks).** `whom_one_writes_to_is_suggested_first_saved_or_not`: people one wrote to are found saved or not, among equals the one written to most stands first, and without words the most written to. The same function serves Mail, Calendar and whoever asks. Middle of eight calls with 10,000 contacts and 2,000 people written to: 28 to 44 ms; with 80 contacts 10 to 13 ms. The calendar app 9d86a33c was installed and ran beside Contacts on that server; it does not ask for suggestions yet. Not walked with the mail app: its version that calls Contacts needs the pair with services. The interface it was built against (`deps/contacts.wit`) is the one of today.

**For other apps (B, server 73fdd82f, with a second app written for the trial).** `find` and `known`: `other_plugins_find_people_with_every_address_best_first`, `other_plugins_learn_which_addresses_stand_in_a_book`, `other_plugins_see_only_what_the_person_may_see` (a private card in a shared book stays unseen, a share taken away ends at once), `a_card_from_a_phone_is_found_before_contacts_was_ever_opened`. Middle of eight calls, measured in the app that asks: 13 to 33 ms with 10,000 contacts, 29 to 94 ms with 33,511; `known` with 50 addresses 10 to 14 ms.

**One person's list no longer reads everybody's contacts.** With 67,000 cards of other people on the server a question of a person with none took PostgreSQL 58 ms, now 1 ms. All 41 places are changed. With 10,000 own contacts beside those: list 68 ms, search 45, merge 54, history 46.

**The window for a photo (B, server a2f98fe7).** Taken by click, by Enter on the picture and by Enter on the button, each time saved and on the card; Escape closes the window and leaves the form.

**Names for a screen reader (B).** On 11 pages every button, link, field and frame has a name, every page has one heading of the first level, one main part and its language. This is a check of the markup, not a run with a screen reader.
