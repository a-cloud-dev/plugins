# Score card of the chat

Yardstick: Slack, as described in its public help. State of 2026-12-23, SDK 1dc74ef, a.cloud 6496f3cd.

**How to read it.** Weight 3 is used daily, 2 weekly, 1 rarely. The state compares with Slack: **better**, **equal**, **worse**, **missing**. The proof is a test in `tests/` (real PostgreSQL, with the stand-in of the SDK for the rooms of the server), a test in `page/`, or **run**: a scripted browser with two people signed in to a real a.cloud. *Tried by eye* means it was only looked at in a picture. `CR n` is an entry in `CORE-REQUESTS.md`.

Runs and pictures were made with one correction in a private copy of the SDK: the unit of the times, `CR 1`. With the official SDK every message carries the year 9999 until that is fixed.

## 1. Functions

### Messages

| Weight | Function in Slack | State | Proof or gap |
| --- | --- | --- | --- |
| 3 | Write and send with Enter, shown at once | equal | run, `what_is_said_is_shown_once_to_everybody_in_the_room` |
| 3 | Others see it without reloading | equal | run |
| 3 | Open a channel and type at once | worse | one click into the field first: CR 2. Letters typed without focus do not act as shortcuts in a room, `a letter never leaves the room` |
| 3 | Edit, also the last one with ↑ | equal | run, `only_the_author_edits_and_an_admin_may_delete` |
| 3 | Delete, after a question | equal | same test |
| 3 | React, three quick ones on hover, all by search | equal | run, `a_reaction_is_given_and_taken_back`. No own emoji |
| 3 | Mention a person, @channel, @here | equal | run, `a_mention_counts_and_is_listed_under_activity` |
| 3 | Bold, italic, struck, code, lists, quotes by signs, keys and buttons | worse | `words are formatted as they are written in Slack`. The signs stay visible while writing |
| 3 | Files: choose, paste, drop; pictures shown in the text | worse | run for choosing, `a_file_is_sent_kept_and_offered`. Paste and drop not tried yet. Up to 20 MB, Slack 1 GB. Opening takes a dialog: CR 4 |
| 3 | Links | worse | a dialog before leaving: CR 4. No preview of the page |
| 3 | Who is typing | equal | run |
| 2 | Seen by | better | Slack does not show it. Seen in a picture |
| 2 | Quote a message in an answer | better | Slack only shares a link |
| 2 | Forward with own words, to several | equal | `a_message_is_passed_on_with_its_author` |
| 2 | Pin | equal | `pins_and_bookmarks_belong_to_the_room` |
| 2 | Drafts, kept and listed | equal | `a_draft_waits_until_it_is_sent` |
| 2 | Send later | missing | CR 6 |
| 1 | Record sound or video | missing | not planned before the calls |

### Threads

| Weight | Function in Slack | State | Proof or gap |
| --- | --- | --- | --- |
| 3 | Answer beside the channel | equal | run, `an_answer_in_a_thread_reaches_those_who_follow_it` |
| 3 | List of followed threads with new answers | worse | same test. Answers are opened, not written in the list |
| 2 | Follow, stop following | equal | same test |
| 2 | Also send to the channel | equal | `an_answer_also_sent_to_the_channel_stands_in_both` |
| 2 | More than the newest answers of a long thread | missing | a note says so |

### Finding the way

| Weight | Function in Slack | State | Proof or gap |
| --- | --- | --- | --- |
| 3 | Side bar with starred, channels, direct messages, counts | worse | counts stand in brackets: CR 10 |
| 3 | Jump to a conversation by name | equal | run. Other key: CR 5 |
| 3 | Unread in all conversations, mark all | equal | `reading_clears_the_count_and_unread_brings_it_back` |
| 3 | "New" line, start where one stopped | equal | `messages of one person stand together and new ones get a line` |
| 3 | Mentions | worse | only the newest messages of the newest rooms: CR 8 |
| 3 | Search with from, in, has, before, after, on, is, "words", -word | worse | `the_modifiers_narrow_the_search`. No `during`, `with`, `rep*`, no order by relevance |
| 2 | Own sections | equal | `conversations_are_starred_and_sorted_into_own_sections`. Moved by menu, not by dragging |
| 2 | Save for later, archive, complete | equal | `a_message_is_kept_for_later_and_ticked_off` |
| 2 | Reminders, at a message or free | better | `a_reminder_rings_once_and_only_for_its_owner`; also understands German, `reminders are read in both languages` |
| 2 | Shortcuts, with a list of them | worse | those with Shift, Alt and ↑ as in Slack. Ctrl Shift T belongs to the browser, Ctrl K to the cloud |
| 2 | Slash commands | worse | `commands_do_what_they_say`. 23 of them, no `/dnd`, `/collapse`, `/huddle` |

### Conversations and people

| Weight | Function in Slack | State | Proof or gap |
| --- | --- | --- | --- |
| 3 | Direct message, group | equal | `people_are_invited_removed_and_written_to` |
| 2 | New channel with topic and people | equal | `a_listed_channel_is_found_and_entered_after_a_yes` |
| 2 | Join a public channel | worse | somebody inside lets in: CR 7 |
| 2 | Notifications: all, mentions, none | equal | `commands_do_what_they_say` |
| 2 | Status with an end, away | equal | `a_status_is_seen_by_others_until_it_is_over` |
| 2 | Invite, remove, roles, rename, topic | equal | `only_those_who_manage_a_room_change_it` |
| 2 | Links on top of the channel | equal | `pins_and_bookmarks_belong_to_the_room` |
| 1 | Do not disturb, own words that notify | missing | CR 13 |
| 1 | Canvas, lists, workflows, apps, external channels | missing | other plugins or not planned |
| 3 | Huddles and calls | missing | later, from `originals/calls` |

### Safety

Strangers, removed people and encrypted rooms: `a_stranger_reaches_nothing_of_a_room`, `who_was_removed_loses_every_way_in`, `a_hidden_channel_cannot_be_wished_for`, `an_encrypted_room_is_shown_but_not_written`, `a_person_who_is_gone_leaves_nothing_behind`.

## 2. Clicks and keys

Counted from an open channel. Slack is counted from its public help, not measured beside ours.

| Task | Slack | Chat |
| --- | --- | --- |
| Open another channel and say something | 1 click, text, Enter | 2 clicks, text, Enter: CR 2 |
| Correct the last message | ↑, text, Enter | same |
| React with a quick one | hover, 1 click | same |
| Answer in a thread | hover, 1 click, text, Enter | same |
| Mention somebody | @, two letters, Enter | same |
| Jump by name | Ctrl K, letters, Enter | Ctrl J, letters, Enter |
| Next conversation | Alt ↓ | same |
| Save for later | hover, 1 click | same |
| Remind tomorrow | hover, 3 clicks | same |
| Open a link | 1 click | 2 clicks: CR 4 |

## 3. Speed

Not measured yet with 10,000 messages and a release build of the server. In the runs an own message stands on the own screen after 24 to 70 ms, on the other one after 0.8 s; that was a debug build.

## 4. Better than Slack

1. Who has seen a message is shown.
2. A message can be quoted in the answer, not only linked.
3. Reminders are understood in German as well as in English.

## 5. Open

Weakest first: the focus (CR 2), the speed measurements, pictures of all screens at 768 px and of loading and error states, a run with a screen reader, paste and drop of files.
