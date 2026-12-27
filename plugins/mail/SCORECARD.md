# Score card of Mail

Yardstick: Gmail on the web, from its public help (support.google.com/mail/answer/…, number in brackets). Weight: 3 daily, 2 weekly, 1 seldom. State: ⬇ worse, = equal, ⬆ better, – missing. Proof: a test in `tests/` or `page/`, or a walk in a real a.cloud (`walk`). What a walk has not shown yet is not called better.

## Reading

| W | Gmail | Ours | Proof |
| --- | --- | --- | --- |
| 3 | Conversations: answers under one subject (5900) | = | `reading::an_answer_joins_the_conversation`, walk |
| 3 | Inbox with sender, subject, first words, date, unread in bold | = | `reading::the_inbox_lists_the_newest_first_with_counts`, `page: the list shows…`, walk |
| 3 | Earlier quoted text is folded | = | `reading::a_conversation_shows_its_text_and_trims_what_was_quoted`, walk |
| 3 | HTML mail as it was sent, pictures after asking | = colours, lists, tables, line breaks, pictures after asking | `pictures/newsletter-1440-light.png`, `pictures/lines-1440-light.png`, walk |
| 3 | All new messages of a conversation stand open, line breaks stay | = until 2026-12-24 only the last stayed open after it counted as read, and breaks inside a paragraph were lost | `page: every new message of a conversation stays open…`, walk with plain text and HTML |
| 2 | Files of a conversation as tiles in the list, one click opens them | = three names and "and more", also on a phone, not in the compact list nor beside a conversation; 0.33 s from the click to the open picture | `reading::attachments_are_handed_over_when_asked_for`, `page: a file in the list opens at once…`, `pictures/list-files-1440-light.png`, `pictures/list-files-375-dark.png`, walk |
| 3 | Attachments as tiles, open large, download (7280128) | = pictures, texts and tables as plain text (first 20,000 bytes); ⬇ PDF and office files show their text (a PDF of 8 MB in 1.1 s), not their look; that needs opening files with their app | `pictures/document-1440-light.png`, `reading::attachments_are_handed_over_when_asked_for`, `page: an attachment opens large…`, `page: a text attachment shows what is inside`, `reading::a_text_attachment_can_be_looked_into`, `pictures/attachment-1440-light.png`, `pictures/conversation-1440-light.png` |
| 2 | Save an attachment to Drive | = Files | `writing::an_attachment_goes_to_the_files` |
| 2 | Answer an invitation in the mail: yes, maybe, no | = on top of the mail, needs the calendar app; says who sent the mail when it was not the organizer; names the dates at the same time, where Gmail lists the whole day; walked again with Calendar bb0bc5af: answered, answered anew, called off; with Calendar 88fd3b95 also to an address only Mail knows; `pictures/invitation-by-mail-address-1440-light.png` | `invitations::an_invitation_is_read_and_answered_by_the_calendar_app`, `invitations::dates_at_the_same_time_are_named_but_not_the_event_itself`, `invitation: an invitation stands on top of its mail…`, `pictures/invitation-1440-light.png`, `invitation-375-dark.png`, walk |
| 2 | Next and previous conversation | = | walk |
| 2 | Reading pane beside or below the list (18522) | = every row of the narrow list has the same height, 26 of 26 measured at 1440, 1100, 375 and 320 px | walk, `pictures/beside-1440-light.png` |
| 2 | Default, unread first, starred first (18522) | = | `inbox::unread_or_starred_mail_comes_first`, `inbox::unread_mail_beyond_the_first_section_is_not_lost`, walk |
| 1 | Priority inbox (18522) | ⬇ important is unread mail from people one wrote to in the last 100 sent conversations, from senders marked important, and from senders whose mail is nearly always read (at least three among the last 100 conversations, newsletters and the like left out), or with two words in the subject that nearly always got read, if the person leaves mail unread at all; unread mail newer than the newest read one says nothing yet; marking counts for the sender of the last message, not for one conversation; Gmail also learns from what others do | `inbox::whose_mail_is_always_read…`, `inbox::words_of_mail_that_is_always_read…`, `pictures/important-1440-light.png`, `inbox::whoever_was_marked_important…`, `only_who_wrote_last…`, `page: who is important…`, `inbox::important_mail_comes_first_then_starred_then_the_rest`, `pictures/priority-1440-light.png` |
| 1 | Several inboxes side by side (18522) | – | |
| 2 | Categories as tabs, with the number of unread mail (3094499) | = Rules by sender, words and way out; people one wrote to stay in the first tab | `inbox::new_mail_is_sorted_into_tabs`, `inbox::people_i_wrote_to_stay_in_the_first_tab`, `pictures/promotions-1440-light.png` |
| 2 | Correct a category by moving, for later mail too | = Gmail asks a second time, here the undo takes it back | `inbox::moving_a_message_teaches_its_sender_and_is_undone` |
| 1 | Original message, download | = | `reading::the_original_shows_what_arrived` |
| 1 | Bring mail along from elsewhere | ⬇ files of Google Takeout, Thunderbird, Apple Mail and single messages, of any size; Gmail fetches from an account by itself. Places, labels, stars and unread marks of Gmail come along, and an import that was broken off goes on when the same file is chosen again. Walked with invented files: 58 MB with 5,000 messages in 2 min 35 s, 115 MB with 10,000 in two sittings, none lost, none twice. Label names of Gmail known in English and German, not tried with a real export | `importing::*`, `import::tests::*`, `page/import.test.ts`, `pictures/import-running-1440-light.png`, `pictures/import-375-dark.png` |
| 1 | Print (8255) | – core request 11 | |
| 1 | Density of the list, three steps | = | walk |
| 1 | Translate, summaries | – | |

## Putting away

| W | Gmail | Ours | Proof |
| --- | --- | --- | --- |
| 3 | Archive, and undo (6576) | = | `acting::archiving_moves_out_of_the_inbox_and_can_be_undone`, `page: archiving…`, walk |
| 3 | Take back with `z` (6594: "undo last action") | ⬆ the last 20 actions one after another, also when the message with the button is gone; star and read too | `page: one key takes back several…`, `page: an undo that failed can be tried again`, `acting::several_actions_are_taken_back_one_after_another`, walk: four actions back in 0.4 s |
| 3 | Delete, trash, delete for good | = | `acting::deleting_goes_to_the_trash_first_and_then_for_good` |
| 3 | Read, unread, star | = one star, no other colours | `acting::reading_and_starring_are_undone`, `page: marking an open conversation unread…` |
| 3 | Select several, a range, all; act on everything that matches | = | `acting::everything_that_matches_is_changed_at_once`, walk |
| 3 | Labels: give, remove, make while giving (118708) | = | `acting::labels_are_made_given_renamed_and_removed`, walk |
| 2 | Labels in levels, colours, hidden | = | `acting::a_label_name_is_used_once`, walk |
| 2 | On a phone: hold a conversation to choose it, then tap the others | = | walk with real touch on 73fdd82f |
| 2 | Right click on a conversation (menu of the row) | = answer, forward, put away, snooze, move, label, mute, spam, mail of this person; also with Shift+F10; a row outside the chosen ones stands for itself; no "open in a new window", a drawing area cannot open one | `menu: the menu of a row…`, `menu: beside an open conversation the menu…`, walk on 73fdd82f, `pictures/menu-1440-light.png` |
| 2 | Drag a conversation onto a label | – core request 9 | |
| 2 | Move to a folder | = | `acting::folders_are_made_filled_renamed_and_deleted` |
| 2 | Snooze with suggestions and own time (7622010) | = comes back at its time, unread and with a notice, nobody has to look | `sorting::a_snoozed_conversation_comes_back_unread`, `sorting::the_end_of_a_snooze_is_told_once` |
| 2 | Mute (16594169) | = | `acting::a_muted_conversation_stays_out_of_the_inbox` |
| 2 | Report spam, not spam (1366858) | ⬇ sorts at arrival by sender and by words of the subject, each for this person; a sender two people of the server reported and nobody defended is spam for all who do not know them, never a colleague; Gmail learns from millions | `spam::spam_teaches_by_sender_and_not_spam_takes_it_back`, `spam::spam_teaches_by_words_but_never_hides_known_people`, `spam::a_sender_two_colleagues_reported…` |
| 2 | A forged sender is recognised (SPF, DKIM, DMARC) | = a mail whose domain disowns it goes to spam with a red warning, reaches neither calendar nor contacts and gets no absence reply; "sent by", "signed by" or "not confirmed" in the details; an unreachable name server condemns nobody. Signatures checked against mails signed by dkimpy, walked over port 25 with four mails and a name server of the test (0.06 to 0.12 s each); not yet with mail from the real internet; ⬇ no question mark beside the name in the closed head | `proving::*`, `proof::tests::*`, `page: a forged message warns…`, `pictures/forged-1440-light.png`, `pictures/origin-375-dark.png` |
| 1 | Block a sender (8151) | = | `sorting::a_blocked_sender_lands_in_spam` |
| 1 | Unsubscribe (15433283) | = beside the sender, one click and one answer, the server asks the sender (RFC 8058) if the signature of the mail is genuine; otherwise the page of the sender opens. ▲ the list of subscriptions shows who still writes three days after. A list that only takes a mail gets one, and the question names the address; it then says "Request sent". Not yet tried with a real sender | `farewells::*`, `farewell::call::tests::*`, `leaving: a newsletter is left with one click and one answer`, `leaving: a list that takes only a mail says whom it writes to`, `pictures/unsubscribe-1440-light.png`, `pictures/unsubscribe-by-mail-1440-light.png`, walk up to the request |
| 1 | List of all subscriptions (15621070) | = one click unsubscribes by the web or by mail, the page of the sender only where there is no other way; messages of the last 30 days are counted, at most 200 | `farewells::*`, `inbox::messages_of_a_sender_are_counted_once_and_for_30_days`, `inbox::senders_with_a_way_out_are_listed_for_their_reader_only`, `pictures/subscriptions-375-light.png` |
| 1 | Trash and spam empty themselves after 30 days | = by an hourly job while nobody looks, 2,000 messages an hour, counted from the day a message came into the folder, also when a mail program moved it there | `inbox::the_trash_empties_itself_after_30_days` |

## Writing

| W | Gmail | Ours | Proof |
| --- | --- | --- | --- |
| 3 | Write, reply, reply to all, forward | = | `writing::a_message_is_sent_and_can_be_called_back`, `page: a reply stands below…`, `pictures/answer-1440-light.png`, walk |
| 3 | Suggested recipients | = as chips, with arrow keys, Enter and comma, from earlier mail, the contacts app and the directory of the server, also colleagues who never wrote (34 ms) | `writing::people_are_suggested_from_earlier_mail`, `writing::colleagues_are_suggested_before_they_ever_wrote`, `pictures/colleagues-light.png`, `peers::people_of_the_address_books_are_suggested_too`, `pictures/writing-1440-light.png`, walk |
| 2 | People one writes to turn up in Contacts, telephone numbers from signatures too | = each mail counted once, also one sent by a phone | `peers::the_contacts_app_hears_whom_one_wrote_to…`, `peers::the_contacts_app_hears_once_of_every_new_mail`, walk with Contacts 8de916f9 |
| 3 | Drafts save themselves | = one draft in two windows becomes two drafts with their files, and says so (`writing::a_draft_open_in_two_windows…`, `a_file_that_is_gone…`, `page: a draft written on in two windows…`, walk); 0.7 seconds after the last letter, at the latest every 2 seconds; a window asks before it is lost, an answer below its message cannot, core request 14 | `writing::a_draft_keeps_its_formatting_and_attachments`, `page: what is typed without a pause…`, `a half written recipient never keeps…`, `a draft with nothing but a hidden copy…`, walk: typed, then another app, reload, settings, back, minimise, close |
| 3 | Bold, lists, links | = | `doc::formatting_becomes_plain_mail_html` |
| 3 | Attach files | = 20 MiB, Gmail 25 MB | `writing::a_draft_keeps_its_formatting_and_attachments` |
| 3 | Undo send, 5 to 30 seconds (2819488) | = up to 30 seconds | `writing::it_is_too_late_once_it_left`, walk |
| 3 | Ctrl+Enter sends | = from the text too; with several windows open it asks to press Send in the right one, core request 1 | `page: two messages are written side by side…`, walk |
| 2 | Several messages at a time, small and full window | ⬆ the windows stay while one walks through Mail, and one stays as a pill in every other app and leads back to the same place; in Gmail leaving the page ends writing | `page: two messages are written side by side…`, `page: a window stays while the person is in another app…`, walk on 5aec211c, `page: what is being written stays…`, `page: a draft that is already open…`, `pictures/windows-1440-light.png`, `pictures/windows-768-dark.png`, walk |
| 2 | Send later (9214606) | = | `writing::a_message_waits_until_its_time` |
| 2 | Question about a forgotten attachment or subject | = | `page: writing without a subject…`, walk |
| 2 | Signatures, for new messages and replies (8395) | = without pictures | `writing::one_signature_is_for_new_messages`, walk |
| 2 | Attach from Drive | = Files | `writing::a_draft_keeps_its_formatting_and_attachments` |
| 2 | Pictures inside the text | – core request 12 | |
| 3 | Sending never waits for the draft | = the window closes at once and comes back when sending fails; the text also stays when saving or discarding fails, and a failure is said when the next message is already open | `page: an answer that failed while the next one…`, `page: closing keeps the window…`, `page: a draft that could not be discarded…`, `page: sending works while a save is running…`, `page: a message that could not be sent…` |
| 1 | Templates (14864208) | = | `writing::templates_belong_to_one_person`, walk |
| 1 | Another sender address (22370) | = those the administrator gave | walk |
| 1 | Confidential mode (7674059) | – | |
| 1 | A discarded draft comes back | ⬆ from the trash; Gmail deletes it | `writing::a_discarded_draft_can_be_brought_back` |

## Finding

| W | Gmail | Ours | Proof |
| --- | --- | --- | --- |
| 3 | Words in sender, subject and text | = after the first minutes of indexing | `search::words_inside_a_message_are_found`, walk |
| 2 | Operators: from, to, subject, has, is, in, before, after, older_than, larger, OR, -, "" (7190) | = | `search::operators_narrow_the_search`, unit tests of the parser |
| 2 | Form for the search | = at the right end of the search field | `menu: the one search field…`, walk |
| 2 | Suggestions while typing | = mails by their subject, people one knows and one's own earlier searches, which can be forgotten; earlier searches show with the first letter or ↓, in Gmail with the click already, core request 16 | `menu: the search offers mails while typing…`, `menu: the one search field…`, `search::earlier_searches_are_kept_for_their_person_only`, walk on 73fdd82f, `pictures/search-1440-light.png` |
| 3 | The words looked for are set off in the results | = in sender, subject, preview and inside the opened mail; the messages that hold the words open by themselves, up to five | `search::a_hit_names_the_messages_that_hold_the_words`, `page: a hit opens at the message…`, `pictures/search-hit-1440-light.png`, `parser: words_that_are_looked_for_are_marked…`, `page: a search marks its words…`, walk on 5aec211c |
| 2 | Narrowing results with a press | = sender, time, attachments, unread | `page: a search marks its words…`, `page: a search is narrowed to a sender and a time…`, walk on 5aec211c |
| 1 | Operators in the language of the person | ⬆ `von:lena` works too | `search::operators_in_both_languages` |
| 1 | Words inside attachments | = texts, tables, PDF, Word, Excel, PowerPoint and OpenDocument, the first three files of a message, 8 MB together, the first 16 KB of a message with its files; read by a job of its own, so a bad file holds up nothing. Not: scanned pages, locked files | `search::words_inside_a_text_attachment_are_found`, `search::words_inside_a_document_are_found_once_it_was_read`, `peek::tests::*`, walk with files of Chromium, reportlab, matplotlib, python-docx, openpyxl and python-pptx |

## By itself

| W | Gmail | Ours | Proof |
| --- | --- | --- | --- |
| 3 | New mail appears without loading | = | `sorting::changed_mail_reloads_open_pages` |
| 2 | Filters: conditions, actions, for older mail too (6579) | = they forward too, to an address that agreed; they act while a mail is delivered, before anybody sees it | `arriving::a_filter_for_words_works_while_nobody_looks`, `sorting::a_filter_is_applied_to_older_mail`, `forwarding::a_filter_forwards_what_fits_and_keeps_it`, `pictures/forward-filter-1440-light.png`, walk |
| 3 | Notice of new mail: first tab, all, never (1075549) | = 0.1 s after the mail came | `arriving::new_mail_is_told_once_to_its_owner`, `arriving::a_person_chooses_what_is_told`, walk |
| 2 | Absence reply (25922) | = with first and last day, once a week to each person, never to a list or a machine; on wish only to people one has written to, where Gmail asks for its contacts | `sorting::the_absence_reply_is_kept`, `office::tests::an_absence_answers_each_person_once…`, `office::tests::an_absence_may_answer_only_people_one_wrote_to` |
| 1 | Forward all mail (15162918) | = the address gets a code of nine digits and nothing goes there before it is entered; spam is never forwarded, two mailboxes that forward to each other stop; mail already here is not sent on | `forwarding::an_address_agrees_with_its_code_before_anything_goes_there`, `forwarding::all_mail_leaves_for_another_server_but_spam`, `forwarding::two_mailboxes_that_forward_to_each_other_stop`, `page: an address is added, and nothing goes there before its code`, walk between two people of one server; not yet to a foreign server |
| 1 | Delegation | – core request 11 | |

## Everywhere

| W | Gmail | Ours | Proof |
| --- | --- | --- | --- |
| 3 | Keys (6594): j k o u x e # ! r a f c / ? s b l v z g+… *+… | = while a window for writing is open only with the list or the conversation in focus | `page: keys of the list…`, `page: letters beside the text…`, walk |
| 3 | Phone: swipe to archive | = names what it will do while the finger moves | walk with touch at 375 px |
| 3 | Phone: the most used commands of a conversation on one line | = | `page: a phone keeps…`, `pictures/conversation-375-light.png` |
| 3 | Dark | = | pictures of the walk |
| 3 | Empty, new, nothing found, gone, failed, loading | = a person without any mail finds the way to bring it along; a failed action puts the row back and says so | `page: a refused action…`, `page: a new inbox shows…`, `pictures/state-…` |
| 2 | Two languages | = | `texts.test.ts` |

## Mail programs

Walked on 2026-12-25 with the programs themselves against a server of this machine: Thunderbird 153.9 esr, Evolution, Geary 44, Claws Mail, NeoMutt, Alpine; mbsync, OfflineIMAP, fetchmail, getmail; msmtp, swaks. Before that with `smtplib` and `imaplib` of Python. Outlook and Apple Mail are not tried, they do not run here.

- Thunderbird: folders with their roles, read, star, tag, new folder, move, copy, delete, a PDF of 8 MB, search on the server, a draft replaced once, sending with Bcc, an unknown receiver named in its error. New mail stands there 40 ms after it was accepted.
- mbsync and OfflineIMAP: 24 mails byte for byte the same in both directions, with folders and marks.
- NeoMutt, Evolution, Geary, Claws: list, read, move or delete, send. Alpine: signing in only.

| W | Gmail | Ours | Proof |
| --- | --- | --- | --- |
| 3 | Mail from other servers comes in, encrypted and not | = 70 to 170 ms, 20 MB in 8.7 s; no relay for strangers | `ports::…`, walk |
| 3 | A phone reads, sorts, searches and marks (7126229) | = signs in with an app password | `programs::…` (11 dialogues), walk |
| 3 | A phone hands in mail | = 70 ms on 587 and 465 | `ports::…`, walk |
| 2 | A waiting program hears of new mail at once | = 16 to 21 ms after the mail was accepted | `programs::an_idle_program_hears_of_a_new_mail_and_of_what_the_app_does`, walk on aefbcff5 |
| 2 | A program that comes back reads only what changed | ⬆ QRESYNC, which Gmail does not offer | `programs::a_program_that_comes_back_hears_only_what_changed` |
| 3 | What a program sends lies under Sent, once | = the server keeps the copy; a program that uploads its own, as Thunderbird and Claws do, replaces it. Gmail does the same | `copies::*`, walk with Thunderbird, Evolution, Claws |
| 1 | Marks of programs (`NonJunk`, `$Forwarded`) are no labels | = | `odd::a_letter_from_nobody_says_so_and_marks_of_programs_are_no_labels` |
| 3 | Odd letters of the world are readable | = 87 letters made for it and the 47 of the test collection of CPython, sent over port 25 and opened in the app: wrong, missing or unknown character sets, raw bytes in the head, parts without boundary, 3,000 parts, a megabyte in one line, empty HTML beside words, `format=flowed`. Refused at the door: more than 256 KB of head, bare LF or CR. Uuencoded files stay text, a mail nested 200 deep shows nothing | `mime::odd_tests::*`, `drawn::tests::an_endless_line…`, `page: many attachments…`, walk |
| 2 | Reply to all reaches everybody | = until 0.8.6 a list of more than some sixty people was cut silently | `odd::everyone_a_letter_went_to_is_there_to_be_answered` |
| 1 | Old mail uploaded by a program is not filtered or told | = | `arriving::old_mail_a_program_uploads_is_neither_told_nor_filtered` |
| 3 | Mail to other servers | = encrypted where the other side can, the next server after a silent one, five days of patience, a notice after a day and at the end that names the person and the reason in words; a slow server holds up nobody else; a mail that was refused stays readable in Sent. ⬇ no DKIM signature yet (request 20). Walked between two a.clouds in networks of their own behind a router: mail and answer land in one conversation with SPF confirmed, a refused address comes back within seconds, a server that greets after 20 s gets its mail and holds up nobody, one that says "later" and one that is silent are tried again; not yet with a mail server of the internet | `leaving::*`, `office::errands_tests::*`, `abroad::tests::*`, `pictures/two-servers-1440-light.png`, walk |
| 3 | Large attachments: send 25 MB, open 28 MB | = saved in 3.9 s, sent in 3.8 s; until 0.5.0 sending failed from about 8 MB on. Files of a conversation come in portions, the opened one first; a mail above 36 MB is refused at the door, the sender is told | `writing::a_file_that_fits_into_the_draft_can_also_be_sent`, `reading::many_large_files_come_in_portions…`, `mime::tests::packed_bytes_come_back_however_they_are_cut`, `menu: a file too large…`, walk: 25 MB between two servers and 27 MB from outside, byte for byte |

With 50,000 mails in the inbox: open 41 ms, unread 41 ms, search by sender 78 ms, the newest 50 heads 89 ms, the marks of all 50,000 in 1.9 s, 1000 heads in 1.4 s. A file of 15 MB came back byte for byte in 3.6 s.

## With 50,000 messages, before the core gets faster

One mailbox with 50,280 invented messages in 36,000 conversations, 73,000 in the whole app. Release build of server 327240cd and PostgreSQL 17 on the same computer, each address 20 times over HTTP until the last byte, 2026-12-25. One call to the server for each opening; "sent" is compressed; queries are counted in the log of PostgreSQL for one opening. "Before" is 0.8.8, "now" is 0.8.10.

| Page | Before, median / slowest ms | Now, median / slowest ms | KB sent | Queries before | Queries now |
| --- | --- | --- | --- | --- | --- |
| Inbox, first tab | 46 / 65 | 44 / 52 | 4.3 | 234 | 170 |
| Promotions | 42 / 61 | 34 / 42 | 2.6 | 204 | 162 |
| Social, empty | 37 / 56 | 31 / 36 | 2.4 | 196 | 180 |
| All mail | 43 / 63 | 39 / 47 | 4.3 | 206 | 164 |
| Starred | 40 / 66 | 33 / 41 | 4.3 | 249 | 154 |
| Unread only | 49 / 72 | 43 / 54 | 4.1 | 212 | 168 |
| Drafts | 37 / 51 | 29 / 37 | 2.7 | 200 | 156 |
| Sent | 33 / 68 | 27 / 32 | 2.4 | 215 | 174 |
| Bin | 37 / 58 | 28 / 35 | 2.6 | 196 | 156 |
| Conversation of one mail | 57 / 88 | 54 / 64 | 4.6 | 294 | 243 |
| Conversation of 200 mails | did not open | 85 / 97 | 7.2 | – | 340 |
| `from:lena` | 127 / 176 | 102 / 108 | 3.3 | 196 | 152 |
| Search by subject | 121 / 145 | 96 / 103 | 3.9 | 222 | 158 |
| Files only | 79 / 100 | 61 / 66 | 3.7 | 320 | 208 |
| Search for a word | 799 / 984 | 591 / 624 | 5.1 | 459 | 410 |
| Search for two words | 2519 / 2887 | 587 / 628 | 2.4 | 693 | 248 |
| Settings, filters | 39 / 51 | 30 / 47 | 2.4 | 231 | 191 |

Whose queries they are, now:

| Page | All | "is this connection fresh" | grants | schema | person | Mail's own | ms of Mail's own |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Inbox, first tab | 170 | 83 | 24 | 17 | 3 | 22 | 9 |
| Conversation of one mail | 243 | 119 | 33 | 22 | 3 | 42 | 9 |
| Conversation of 200 mails | 340 | 166 | 58 | 27 | 3 | 33 | 12 |
| Search for a word | 410 | 199 | 24 | 18 | 1 | 27 | 65 |
| Search for two words | 248 | 117 | 30 | 24 | 1 | 36 | 73 |
| Settings, filters | 191 | 93 | 22 | 17 | 1 | 37 | 1 |

The rest is the core's own work for the frame, the session and the search (requests 27 and 33).

In the browser, from the address until the words can be read, 5 times each; the same at 1440 and at 375 px within 20 ms:

| Page | Median / slowest ms | KB | Requests |
| --- | --- | --- | --- |
| Inbox, nothing kept | 358 / 364 | 885 | 37 |
| Inbox, again | 333 / 346 | 18 | 37 |
| Conversation of 200 mails | 398 / 437 | 34 | 46 |

Mended with it: a conversation of more than about 75 closed mails stopped the page, because its drawing area grew over 4000 px. Now the first three and the last three closed ones stand there, and "Show 193 more messages" brings 50 at a time (`page: a conversation of 200 messages opens folded…`; walked at 1440 and 375 px, by keyboard, mail 100 opened).

Much of other things, walked on 0.8.11 with 36,000 conversations, 150 labels, 200 filters, a mail to 500 people and six mails of 1.3 MB of HTML in one conversation. Three more pages had stopped and were mended:

- Scrolling the inbox stopped the page after a few hundred rows, because the drawing area takes 256,000 characters at most. Now it gets the 120 rows near the view and keeps those it drew: 2,598 rows wide and 2,448 on a phone, back to the top, to the middle, star there, no empty row seen (`page: a long list sends only the rows near the view`). After 10,000 rows no more are fetched.
- A HTML mail of 1.3 MB could neither be opened nor answered, the call ran out of fuel. Opened mails now share 440 KB of HTML, the newest first and each at least 40 KB; "Only the beginning is shown" and the original stand below. One such mail opens in 0.29 s, six together in 0.38 s, the answer is saved (`drawn: a_mail_reads_no_more_than_it_is_given`). An answer quotes the first 300 KB and marks the cut with "[…]".
- Labels, filters, 500 receivers and "reply to all" to them held.

The person is asked once for each opening, no longer 8 to 14 times, the outgoing mail once instead of three times, and the four fields of a head are searched as one. Several words are one question to the index, no longer one for each word, because it knows the receivers too (`search::a_word_of_the_text_and_a_receiver…`), and a search goes over the letters once instead of eight times (`search::a_long_result_goes_on_where_it_stopped`).

Of the search for a word 780 to 1080 ms are one lookup in the shared index of the server, for a mailbox of six mails as well (request 27).

Walked on f8849ccf: a picture of 3.3 MB and a table of 840 KB sent together, opened and downloaded whole; a star and "unread" reach every chosen conversation, a draft too (`acting::a_star_and_unread_reach…`, `acting::a_draft_can_be_starred`).

Also walked there: three chosen conversations archived and brought back with `z`, a forward that keeps its file, a message called back with its words, one planned for tomorrow.

On a phone in the dark, with touch: open, answer, send, back to the list, nothing wider than 375 px; "Undo" stands once, in the toast, and above the list only when the time to call back lasts longer (`page: a long time to call back…`).

Reading an invitation through the calendar app, in the browser: 36 to 67 ms, the first after a start 101 ms. The conversation does not wait for it.

Suggestions among 50,021 mails: people 12 to 14 ms, mails by subject 31 to 35 ms.

Between two people on 73fdd82f: the absence reply comes back to the writer, mail of a blocked sender goes to spam, and to the inbox again once unblocked.

An empty tab is the slowest list, because the core looks for its label at every conversation (request 7). A search reads the labels only when it names one; that took `from:lena` from 158 to 89 ms.

## After an update

The mailbox of 0.1.0 with 73,255 invented messages in 59,255 conversations was updated to 0.6.1 in under ten seconds, nothing lost. With 73,000 mails and the index being filled: star, archive, bin 66 ms (at worst 84), save a draft 129 ms (154).

## With 10,000 messages

One mailbox with 10,003 invented messages, all of them in the index. Optimised server of 7d7c1397 (the browser: 9628b4f1) and PostgreSQL 17 on the same computer (4 cores). Each address was asked 9 times over HTTP, time until the last byte.

| Page | Median ms | Worst ms |
| --- | --- | --- |
| Inbox, first tab | 49 | 53 |
| Inbox, important first | 52 | 97 |
| Inbox, unread first | 43 | 54 |
| Inbox, starred first | 43 | 50 |
| Promotions | 61 | 74 |
| Social, empty | 60 | 74 |
| All mail | 47 | 54 |
| Starred | 42 | 45 |
| Unread only | 44 | 52 |
| Conversation | 44 | 49 |
| Settings, filters | 37 | 43 |
| Search with an operator (`from:lena`) | 67 | 86 |
| **Search for a word** | **218** | **499** |

First view in the browser, until the first message can be seen: 338 to 371 ms (6 times).

In the browser, same mailbox, from the press until it is seen:

| Action | Median ms | Worst ms | Times |
| --- | --- | --- | --- |
| Archive from the list, row gone | 66 | 74 | 6 |
| Next conversation, until nothing says it is loading | 110 | 136 | 8 |
| Search for a word | 321 | 799 | 4 |
| A letter while writing | 4 | 26 | 12 |

## The ten most frequent tasks

Walked in a real a.cloud (optimised server of 6496f3cd, 90 messages). Seconds: from the first press until the result is seen, typing by a script. Moves with the mouse are not counted.

| Task | Gmail clicks / keys | Ours clicks / keys | Ours seconds |
| --- | --- | --- | --- |
| Read a message | 1 / 1 (`Enter`) | 1 / 1 | 0.2 / 0.1 |
| Archive from the list | 1 / 1 (`e`) | 1 / 1 | 0.1 / under 0.1 |
| Delete from the list | 1 / 1 (`#`) | 1 / 1 | under 0.1 |
| Archive three | 4 / 6 (`x j x j x e`) | 4 / 6 | 0.1 |
| Answer and send | 2 / 2 (`r`, `Ctrl+Enter`) | 2 / 2 | 0.6 |
| Write to somebody known | 2 / 5 | 2 / ⬇ **17**: 3 times Tab to the subject, 11 times Tab through the tool bar into the text, core request 1 | 1.0 |
| Give a label | 3 / 2 (`l`, name, `Enter`) | 3 / 2 | 0.2 |
| Snooze until the first suggestion | 2 / 2 (`b`, `Enter`) | 2 / 2 | 0.3 |
| Search a word | 1 / 2 (`/`, word, `Enter`) | 1 / 2 | 0.3 |
| Undo the last action | 1 / 1 (`z`) | 1 / 1 | 0.4 for four in a row |

Without a mouse, walked on 7d7c1397: write (`c`), choose a person, subject, text, send (`Ctrl+Enter`); then open, answer (`r`), send, archive (`e`) and undo (`z`). Everything is reached, nothing holds the keyboard. The keyboard stands in "To" after `c` and in the text after `r`; after sending it is at the start of the page, and the letters work again at once.

All eight forms (label, folder, search, snooze, filter, signature, template, absence) answer a click on their button and Enter, walked on a2f98fe7.

Review of 2026-12-24, walked on 5aec211c at 1440 and 375: somebody without an address is told so and nothing is offered that cannot work (`page: without an address…`); a refused draft is tried again after 4, 8, 16 seconds, at most every minute (`page: a draft that is refused…`); above the list stands one line (`page: a phone shows only the tabs…`); a mail to oneself stands once (`twins::a_mail_to_oneself…`, `page: changing one message of a mail to oneself…`).

## Clearly better

Compared with the public help of Gmail, not with a trial in an account.

1. A discarded draft comes back from the trash: `writing::a_discarded_draft_can_be_brought_back`.
2. Search operators in the language of the person: `search::operators_in_both_languages`.
3. `z` takes back the last 20 actions one after another, Gmail names only the last one: `acting::several_actions_are_taken_back_one_after_another`, `page: one key takes back several…`. Not for deleting for good, and for sending only until the message leaves.

## Third review, point by point

1. Head of the open message: one edge, name in bold, address beside it, on the phone below it. Done in a drawing area of our own, because `Text` has no bold.
2. No boxes: folded messages, open message and draft stand below each other with one thin line, pictures and texts on the same two edges. Between two open messages the line ends 32 px early, where the menu stands.
3. Quoted text: a button with three dots, named "Show quoted text". The dots stand 8 px inside the edge, that is the padding of the button.
4. Only arrows, with names. **Different from the review:** they stand in the line of the subject, not in the line of the commands, because the elements have no arrow.
5. Phone: back is an arrow (in the line of the subject), archive, delete and unread stay, the rest is in the menu, the search bar goes away while a conversation is open.
6. Tiles always show the name.
7. The state of saving stands beside the title. **Waiting:** the paper clip, fields without labels, `Cc` and `Bcc` exactly on the line of the field (core request 12). "Choose files" stands in the line of "Send" since the review of 2026-12-24, 4 px lower than its neighbours, because `FileField` brings its own margin.
8. The answer stands below its message, its receivers in one line, and "Send" ends at 879 px in a window of 900 px. Where the place for the answer was never on the screen, and on a phone, it opens in a window, with "Send" in sight (`page: an answer whose place was never in sight…`, measured at 1440 by 900 and 600, 768 by 1024, 375 by 812). **Not good yet:** at 1440 by 780 the end of the message was in sight but "Send" is not (core request 12, scrolling). Going to another conversation while writing takes the answer along into the panel.
9. Nothing is wider than 375 px, measured element by element: list, conversation, writing, search, snoozing, all settings and the dialogs for a new label, folder, filter, signature and template, moving, an attachment and saving to Files. The page for the absence was 193 px too wide and is fixed.

## Not done

- Seconds of Gmail: not measurable here, that needs an account there. Its clicks and keys below follow the public help, not a trial.
- Searching for a word takes 0.6 s with 50,000 mails, against the 100 ms allowed, request 27.
- axe over list, conversation, writing and all eight tabs of the settings, light, dark and phone (2026-12-25): no fault of contrast, nothing critical. One thing of Mail's own: a row is read as "Unread, Mia Olsen, Lunch tomorrow?, Wed, December 23, …" and ends with the first words of the mail, so it is not the visible text in the same order. That is meant: the words that count come first.
- Screen reader: the tree a reader gets was read for list and conversation and corrected (drafts, stars, attachments and labels are said, senders are headings, `page: what signs show…`). No walk with a real reader, there is none here.
