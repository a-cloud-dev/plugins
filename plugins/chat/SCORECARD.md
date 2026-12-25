# Score card of the chat

Yardstick: Microsoft Teams, as described in its public help. State of 2026-12-24, SDK 9e4384e, a.cloud 52ea6e80. Rooms and messages are in tables of our own.

**How to read it.** Weight 3 is used daily, 2 weekly, 1 rarely. The state compares with Teams: **better**, **equal**, **worse**, **missing**. The proof is a test in `tests/suite/` (real PostgreSQL, with the stand-in of the SDK for the rooms of the server), a test in `page/`, or **run**: a scripted browser with two people signed in to a real a.cloud. `CR n` is an entry in `CORE-REQUESTS.md`. Some help pages were read only as an excerpt of a search: mentions, saving, tabs, joining by code, meeting now, waiting room, meeting chat.

## 1. Layout

Pictures at 1440 and 375, light and dark: `pictures/`.

| Point | State |
| --- | --- |
| Side bar holds only the five areas | done |
| List column of 320 px, content beside it, one column at a time on a phone | done |
| **One navigation instead of two (owner, 2026-12-23)** | done: a strip of icons, 68 px, on a phone the five areas at the bottom. On a tablet held upright the strip stands too (run at 800 px) |
| Chat list: picture, name, last line, time, unread bold with a dot, Pinned and Recent, filters Unread, Meetings, Muted | done |
| Presence dot in the chat list | done, `the_list_shows_how_the_other_one_is_and_who_is_in_a_group`; a change by hand is seen by the other after 0.3 s (run). A call that begins changes the dot with the next news only |
| One head line instead of two, filters behind one button, no empty strip below (owner, 2026-12-23) | done |
| No numbers in brackets | done, the count stands at the icon |
| Content touches the edges, no white strip, follows the window | done |
| Bubbles: own at the right, others at the left with a picture, name and time once above a run | done |
| Reactions at the lower edge, actions above the bubble, answer quotes in the bubble, no threads in a chat | done |
| Small read sign at the last message, who is typing above the field | done |
| Head: picture, name, tabs, video, call, people, details | done |
| Teams with sign and channels, posts as cards, answers folded, New post, Meet now | done |
| One rounded writing line, format bar on demand | done |
| Formatting visible while writing | done, also when editing |
| Activity in the list, place beside it, message marked | done |
| Calendar: work week, week, day or list. A click on an entry shows people, Join, chat and the link; drawing a span plans a meeting there. One that is near puts Join in the head | done, `a_planned_meeting_stands_in_the_calendar_and_has_a_conversation`, `the week walks over the end of a year`. Entries cannot be moved by dragging. A phone starts with one day; arrows and month stand above it (run). Without a calendar app the page says so and offers "Meet now" (run) |
| Calls: people with pictures of 36 px and icons for video and audio beside the history, filters from All, a call button in each row, the same again and again as one line with a number | done, `page/shared.test.ts`, picture and sound wait for the service |
| Somebody is calling: a card at the top right that moves nothing | done on every page with the card of the kit, also in the calendar (run). The cloud shows a second one above it, CR 38 |
| A call goes on while one looks elsewhere | done: a small window with name and time stays at the lower edge in the chat and in other apps, leads back and ends the call (run: from the call to Teams, then to Files). Without picture and sound, CR 15 |
| Whoever writes has read: the line "New" goes, a chat with my message at the end is not unread | done, `a_chat_i_have_answered_is_not_unread`, `page/shared.test.ts` |
| A group shows up to three pictures of its members, in the list and in its head | done, same test |
| On a phone an open conversation has one bar | done with the `AppHeader` of the kit 0.87.0: way back, name, search and menu stand in the bar of a.cloud, below it only the face with the presence, the tabs and the call buttons. Replies open the same way and the arrow leads back to the channel (run at 375 px). The bottom bar stays below it, CR 38 |
| Joining is not told in a chat of two, and once per person elsewhere | done, `page/shared.test.ts` |
| Drafts in the list, saved messages in the menu of the person | done |

Channels of a team show posts from the start, because subjects keep a busy channel readable. The running conversation can be chosen per channel under Details.

## 2. Functions

### Chat

| Weight | Function in Teams | State | Proof or gap | Help |
| --- | --- | --- | --- | --- |
| 3 | Write, Enter sends, Shift+Enter breaks, others see it at once | equal | run, `what_is_said_is_shown_once_to_everybody_in_the_room` | [page](https://support.microsoft.com/en-us/office/send-and-read-messages-in-microsoft-teams-b29e60ec-76af-4d97-8c3c-a4e36f2b64aa) |
| 3 | Open a chat and type at once | equal | run: opening, changing the chat and opening a thread. On a phone the keyboard stays away until one touches the field | [page](https://support.microsoft.com/en-us/office/send-and-read-messages-in-microsoft-teams-b29e60ec-76af-4d97-8c3c-a4e36f2b64aa) |
| 3 | Edit, delete | equal | run, `only_the_author_edits_and_an_admin_may_delete`. After deleting, the message is hidden for everybody at once, also when the tab is closed right after (run); undo brings it back whole for five seconds, `a_deleted_message_is_hidden_at_once_and_comes_back_whole`, `a_deletion_is_final_after_a_few_seconds_without_anybody_being_there` | [page](https://support.microsoft.com/en-us/office/send-and-read-messages-in-microsoft-teams-b29e60ec-76af-4d97-8c3c-a4e36f2b64aa) |
| 3 | React | equal | run, `a_reaction_is_given_and_taken_back` | [page](https://support.microsoft.com/en-us/office/send-and-read-messages-in-microsoft-teams-b29e60ec-76af-4d97-8c3c-a4e36f2b64aa) |
| 3 | Answer with the message quoted | equal | run | [page](https://support.microsoft.com/en-us/office/send-and-read-messages-in-microsoft-teams-b29e60ec-76af-4d97-8c3c-a4e36f2b64aa) |
| 3 | Mention a person or everybody | equal | run, `a_mention_counts_and_is_listed_under_activity`. `@channel` tells at most 1000 people | [page](https://support.microsoft.com/en-us/teams/notifications-settings/use-mentions-to-get-someone-s-attention-in-microsoft-teams) |
| 3 | Format, seen while writing | equal | run with 12 cases: keys, buttons, lists, quote, code, a part of a word, signs `*so*`, lists by `- ` and `1. `; `what is formatted in the field is sent with signs`. No tables, colours or headings | [page](https://support.microsoft.com/en-us/teams/chat/format-a-message-in-microsoft-teams) |
| 3 | Send files and pictures | equal | run for choosing, also 18 files in one chat: the newest open with one click, an older one is fetched and then loaded from its window, one click more. Up to 20 MB, up to 10 at once. The conversation stays at its end while pictures load (four pages at once, three times). Dropping anywhere in the conversation and pasting tried with made events in a browser, not by hand from a desktop. A click on a file downloads it (run), on a picture shows it large | [page](https://support.microsoft.com/en-us/office/send-and-read-messages-in-microsoft-teams-b29e60ec-76af-4d97-8c3c-a4e36f2b64aa) |
| 3 | Pin, mute, mark unread | equal | run, `conversations_are_starred_and_sorted_into_own_sections`, `commands_do_what_they_say`. A hidden chat comes back with the next message, `a_hidden_chat_comes_back_with_the_next_message` | [page](https://support.microsoft.com/en-us/teams/chat/hide-unhide-mute-add-a-chat-to-favorites-or-mark-a-chat-as-unread-in-microsoft-teams) |
| 3 | Seen marks | equal | seen in a picture. All names, not only the first 20 | [page](https://support.microsoft.com/en-us/office/send-and-read-messages-in-microsoft-teams-b29e60ec-76af-4d97-8c3c-a4e36f2b64aa) |
| 2 | Group chat with a name | equal | run. Named at the start or later under Details, by who manages the group. Who is added is in at once and accepts nothing, `a_group_has_a_name_from_the_start_or_later_and_nobody_has_to_accept` | [page](https://support.microsoft.com/en-us/teams/chat/chat-with-others-in-microsoft-teams) |
| 2 | Save a message and find it again | better | run, `a_message_is_kept_for_later_and_ticked_off`; also with a reminder at a time, `a_reminder_rings_once_and_only_for_its_owner` | [page](https://support.microsoft.com/en-us/teams/chat/save-a-chat-or-channel-message-in-microsoft-teams) |
| 2 | Send later | missing | acts for a person who is away: needs a safety design that the owner sees first | [page](https://support.microsoft.com/en-us/office/schedule-chat-messages-in-microsoft-teams-2fc5ea77-7bb4-4511-8f59-e62bac1c0f6a) |
| 2 | Mark as important or urgent | equal | run, `an_important_message_is_marked_for_everybody_until_it_is_deleted`. In chats an urgent one notifies again every two minutes, at most ten times, until it is read, `an_urgent_message_rings_again_until_it_is_read`, seen on the running server. Not in channels, not for muted chats | [page](https://support.microsoft.com/en-us/teams/chat/mark-a-message-as-important-in-microsoft-teams) |
| 2 | Add pages as tabs | equal | run, `pins_and_bookmarks_belong_to_the_room`. Opens outside, not inside | [page](https://support.microsoft.com/en-us/teams/chat-channels/use-a-tab-in-a-channel-or-chat-in-microsoft-teams) |
| 1 | Parts edited by everybody in a message | missing | not planned | [page](https://support.microsoft.com/en-us/teams/apps-service/send-a-loop-component-in-microsoft-teams-chats) |
| 2 | Commands | equal | run, `commands_do_what_they_say` | [page](https://support.microsoft.com/en-us/office/use-commands-in-microsoft-teams-88f61508-284d-417f-a53d-9e082164050b) |
| 3 | Forward a message | equal | run, wide and on a phone: up to twenty messages at once to up to ten places, chosen by touch or with X, `several_messages_go_on_together_in_their_order`. "Show the original" leads back whoever may see it, `a_forwarded_message_leads_back_only_whom_may_see_the_original`. | [page](https://support.microsoft.com/en-us/office/forward-a-message-in-microsoft-teams-b3190ce7-00da-45aa-978d-a45a7b041d21) |
| 2 | Pinned message at the top | better | run: one line for everybody, the one pinned last, one click leads to it. Up to 100, Teams keeps one. `what_was_pinned_last_stands_first` | [page](https://support.microsoft.com/en-us/teams/chat/pin-a-chat-message-to-the-top-of-a-chat-in-microsoft-teams) |
| 2 | Chat with oneself | equal | run, under New message with the own name, `a_person_writes_to_themselves_in_one_chat_of_their_own` | [page](https://support.microsoft.com/en-us/teams/chat/chat-with-others-in-microsoft-teams) |
| 2 | Choose how much a new member of a group sees | equal | run: nothing or everything, never more than the one who adds them sees, `who_adds_somebody_shares_the_past_only_when_asked_and_never_more_than_they_see`. No choice by days | [page](https://support.microsoft.com/en-us/teams/chat/chat-with-others-in-microsoft-teams) |
| 2 | Polls | equal | run with two people, wide and on a phone: up to ten answers, one or several, names shown or not, ended by who asked. The answer of the other one is seen after 0.3 s. `a_poll_is_answered_changed_and_ended`, `an_open_poll_shows_names_and_takes_several_answers` | [page](https://support.microsoft.com/en-us/teams/apps-service/create-a-poll-in-microsoft-teams) |
| 2 | GIFs and stickers | missing | would need a service from outside | [page](https://support.microsoft.com/en-us/teams/chat/send-an-emoji-gif-or-sticker-in-microsoft-teams) |
| 2 | A chat in its own window | missing | a second window of the browser does it | [page](https://support.microsoft.com/en-us/office/pop-out-a-chat-in-teams-cff95cb0-34af-423f-8f69-fe9106973790) |
| 2 | Files of a chat: sort, move | equal | run, `tests/suite/folders.rs`: folders that everybody of the conversation sees, files move in and out and are uploaded into the open one; sorted by name, person, time and size over all files, 50 on a page. No folder in a folder | [page](https://support.microsoft.com/en-us/teams/files/move-or-copy-files-in-microsoft-teams) |
| 1 | Voice and video messages | missing | needs the microphone, CR 15 | [page](https://support.microsoft.com/en-us/teams/chat/record-a-video-or-audio-clip-in-microsoft-teams) |
| 1 | Translate a message | missing |  | [page](https://support.microsoft.com/en-us/office/translate-a-message-in-microsoft-teams-d8926ce9-d6a6-47df-a416-f1adb62d3194) |
| 1 | Code with colours for its language | equal | run, light and dark: the language is guessed, or named in the first line of the block; 38 names in four families. No choice from a list, `code is coloured for its language and never loses a letter` | [page](https://support.microsoft.com/en-us/teams/chat/use-code-blocks-in-microsoft-teams) |

### Teams and channels

| Weight | Function in Teams | State | Proof or gap | Help |
| --- | --- | --- | --- | --- |
| 3 | Teams with channels, General first | equal | run, `only_owners_change_a_team_and_who_is_removed_loses_its_channels` | [page](https://support.microsoft.com/en-us/teams/teams-channels/explore-the-new-chat-and-channels-experience-in-microsoft-teams) |
| 3 | Posts with subject, answers folded | equal | run, `a_notice_opens_its_place_beside_the_list_and_a_post_names_who_answered` | [page](https://support.microsoft.com/en-gb/office/send-or-reply-to-a-channel-message-in-microsoft-teams-5c8131ce-eaad-4798-bc73-e33f4652a9c4) |
| 2 | Choose between posts and a running conversation | equal | run, under Details, same test as above | [page](https://support.microsoft.com/en-us/teams/teams-channels/choose-your-channel-layout-in-microsoft-teams) |
| 2 | Private channels | equal | run, `a_hidden_channel_cannot_be_joined` | [page](https://learn.microsoft.com/en-us/microsoftteams/teams-channels-overview) |
| 1 | Channels shared with other organisations | missing | not planned | [page](https://learn.microsoft.com/en-us/microsoftteams/teams-channels-overview) |
| 2 | Join by link or code | equal | an open channel is entered with one click and read from its beginning, `a_listed_channel_is_found_and_entered_at_once_with_its_past`; who was removed does not get in again by themself, `who_was_shown_out_does_not_walk_in_again_and_who_left_does`. A team itself has no code | [page](https://support.microsoft.com/en-us/teams/teams-channels/use-a-link-or-code-to-join-a-team-in-microsoft-teams) |
| 2 | Notifications per channel | equal | `commands_do_what_they_say` | [page](https://support.microsoft.com/en-us/teams/teams-channels/manage-channel-notifications-in-microsoft-teams) |
| 2 | Hide channels | equal | run. A hidden channel waits below its team and comes back when somebody mentions one, `a_hidden_channel_stays_away_until_somebody_is_mentioned` | [page](https://support.microsoft.com/en-us/teams/teams-channels/show-hide-or-favorite-a-channel-in-microsoft-teams) |
| 2 | `@team` calls the whole team | equal | run, the whole team is in its open channels, new people get in by themselves; in a private channel it calls those inside, and nobody who left. `who_is_added_is_in_at_once_and_misses_no_call_for_everybody`, `a_team_has_a_general_channel_that_everybody_in_it_enters_at_once` | [page](https://support.microsoft.com/en-us/teams/notifications-settings/use-mentions-to-get-someone-s-attention-in-microsoft-teams) |
| 1 | Only some may post | equal | a switch of the channel: who manages it begins posts, polls, pins and meetings, everybody answers, reacts and joins. Programs are told and held to it. Run wide and on a phone; `where_only_some_begin_everybody_answers_and_nobody_gets_around_it`, `a_program_learns_that_only_some_begin_and_is_held_to_it` | [page](https://support.microsoft.com/en-us/office/change-moderator-roles-and-settings-in-a-channel-in-microsoft-teams-6ac54758-3440-4f6a-9bd5-cebf97cb7ea6) |
| 1 | Archive a team | equal | run, wide and on a phone: an owner puts it away and brings it back with one click, everybody reads, nobody writes; the others see it after 0.3 s, `an_archived_team_is_read_by_all_written_by_nobody_and_comes_back`, `an_archived_team_that_is_dissolved_leaves_channels_that_can_be_used` | [page](https://support.microsoft.com/en-us/teams/teams-channels/archive-or-restore-a-team-in-microsoft-teams) |
| 1 | Tags for groups of people | equal | run: an owner makes them on the page of the team, `@` offers them in its channels, `a_tag_calls_its_people_and_nobody_else`, `a_tag_has_a_name_of_its_own_and_loses_who_leaves_the_team`. No chat with a tag | [page](https://support.microsoft.com/en-us/teams/teams-channels/use-tags-to-mention-groups-in-microsoft-teams) |
| 1 | One post in several channels, announcements | equal | run, wide and on a phone: up to ten more channels, with files, `a_post_goes_to_more_channels_with_its_files_and_only_ones_own`; what one channel refuses is named, the others have it. An announcement shows its subject on a coloured band. In Teams a later change reaches all copies, here each is its own; no picture behind the headline | [page](https://support.microsoft.com/en-us/teams/teams-channels/cross-post-a-channel-conversation-in-microsoft-teams) |
| 1 | Mail to a channel | missing |  | [page](https://support.microsoft.com/en-us/teams/teams-channels/send-an-email-to-a-channel-in-microsoft-teams) |

### Activity

| Weight | Function in Teams | State | Proof or gap | Help |
| --- | --- | --- | --- | --- |
| 3 | Mentions, replies, reactions and missed calls in one list | equal | run, `activity_gathers_mentions_answers_reactions_and_missed_calls` | [page](https://support.microsoft.com/en-us/office/filter-your-activity-feed-02b9ece4-6086-4daa-b4c0-627beeacbf08) |
| 3 | Open the place beside the list, message marked | equal | run | [page](https://support.microsoft.com/en-us/office/filter-your-activity-feed-02b9ece4-6086-4daa-b4c0-627beeacbf08) |
| 2 | Filters, mark all as read | equal | run, `a notice leads to its place beside the list` | [page](https://support.microsoft.com/en-us/office/filter-your-activity-feed-02b9ece4-6086-4daa-b4c0-627beeacbf08) |

### Meetings, calls and presence

| Weight | Function in Teams | State | Proof or gap | Help |
| --- | --- | --- | --- | --- |
| 3 | Picture and sound | missing | waits for the service: CR 15 | [page](https://support.microsoft.com/en-us/teams/meetings/use-meeting-controls-in-microsoft-teams) |
| 3 | Join from the list or with a link or code | worse | run. The link is copied from the entry. No link in the calendar entry: CR 17 | [page](https://support.microsoft.com/en-us/teams/meetings/join-a-meeting-in-microsoft-teams) |
| 3 | Meet now | worse | run, `meeting_now_opens_a_call_page`. Without picture and sound | [page](https://support.microsoft.com/en-us/teams/meetings/start-an-instant-meeting-in-microsoft-teams) |
| 3 | Plan with people, repeat, in the calendar | equal | run, `a_meeting_is_refused_with_a_wrong_time_or_place`; the form says who is not free, perhaps not free or does not show a calendar, and offers up to three times at which nobody is known to be busy (walked with the calendar app 88fd3b9, `the_form_knows_who_is_free`). No grid of everybody's day | [page](https://support.microsoft.com/en-us/teams/meetings/schedule-a-meeting-in-microsoft-teams) |
| 2 | Waiting room | missing | CR 15 | [page](https://support.microsoft.com/en-us/teams/meetings/using-the-lobby-in-microsoft-teams-meetings) |
| 2 | Chat of the meeting stays | equal | run | [page](https://support.microsoft.com/en-us/teams/meetings/access-meeting-chat-in-microsoft-teams) |
| 3 | Ring, accept, decline, missed | worse | run, `a_call_nobody_answers_is_missed_and_strangers_do_not_get_in`. Rings aloud (run) in Activity, Chat, Teams and Calls, but only after one click into the chat, and not under "Do not disturb": CR 15 | [page](https://support.microsoft.com/en-us/teams/calls-devices/get-to-know-the-calling-experience-in-microsoft-teams) |
| 2 | Call from a field for people, history, often called | equal | run, seen in a picture | [page](https://support.microsoft.com/en-us/teams/calls-devices/get-to-know-the-calling-experience-in-microsoft-teams) |
| 3 | Presence by itself | equal | run, `tests/suite/here.rs`: there while the chat is open, away after 5 minutes without a key or the mouse, offline 2.5 minutes after it was closed; what was chosen by hand stays. Others see it within a minute. Work in other apps does not count: CR 16 | [page](https://learn.microsoft.com/en-us/microsoftteams/presence-admins) |
| 2 | Status message with an end | equal | run, `a_status_is_seen_by_others_until_it_is_over` | [page](https://support.microsoft.com/en-us/teams/notifications-settings/set-your-status-message-in-microsoft-teams) |
| 2 | Keys | worse | the areas have 1 to 5, Ctrl with a digit belongs to the browser | [page](https://support.microsoft.com/en-us/accessibility/teams/keyboard-shortcuts-for-microsoft-teams) |
| 2 | Voicemail | missing | needs sound, CR 15 | [page](https://support.microsoft.com/en-us/teams/calls-devices/get-to-know-the-calling-experience-in-microsoft-teams) |
| 2 | Quiet hours | missing | notices to phones come after the release | [page](https://support.microsoft.com/en-us/office/quiet-time-in-microsoft-teams-for-mobile-devices-174c4d2d-c7c1-4228-80a7-031c14f9bcf2) |
| 1 | Forward a call or hand it over | missing |  | [page](https://support.microsoft.com/en-us/teams/calls-devices/transfer-a-call-in-microsoft-teams) |
| 1 | Tell me when somebody is available | equal | run, `whoever_asked_hears_once_that_somebody_is_available`. A switch under the members of a chat of two, one notice | [page](https://support.microsoft.com/en-us/teams/notifications-settings/get-notified-when-someone-s-status-changes-in-microsoft-teams) |

### Safety

Strangers, removed people and encrypted rooms: `a_stranger_reaches_nothing_of_a_room`, `who_was_removed_loses_every_way_in`, `a_hidden_channel_cannot_be_joined`, `an_encrypted_room_is_shown_but_not_written`, `a_person_who_is_gone_leaves_nothing_behind`.

## 3. Clicks

Ours are counted in the app. Those of Teams follow its help and were not measured beside ours.

| Task | Teams | Chat |
| --- | --- | --- |
| Open another chat and say something | 1 click, text, Enter | same |
| React with a quick one | hover, 1 click | same |
| Answer a message in a chat | hover, 1 click, text, Enter | same |
| Open what somebody mentioned me in | 2 clicks | same |
| Remind me of a message tomorrow | not described in the help pages read | hover, 3 clicks |
| Open a link | 1 click | same for https. Browsers get no other address from a surface, an http one is copied |

## 4. Speed

Measured on 2026-12-24 with SDK 871c1bf and a.cloud 873c51e5, on tables of our own, with a release server on 4 cores, server and browser on the same machine. The big channel has 100,000 messages, written into the test database directly. 20 requests one after the other.

| What | Median | Slowest |
| --- | --- | --- |
| Open the channel with 100,000 messages, answer of the server | 57 ms | 62 ms |
| Go back to message 500 | 47 ms | 51 ms |
| Search one word | 104 ms | 114 ms |
| Search `from:` and a word | 89 ms | 101 ms |
| Activity, Teams, Calls | 29 to 46 ms | 51 ms |
| Sending, answer of the server | 47 to 60 ms | |
| Message on the screen of the other person | 157 ms | 385 ms |
| Sending in a channel with 1503 people, answer of the server (8 times) | 124 ms | 147 ms |

These two are of the pair 0.91.0; it was 360 ms before. On the same evening the computer swung by a factor of two for minutes, the same page took 54 and 147 ms in one row; then a message took 355 ms. The best values are those of the table, so nothing became slower, but the rest of the table was not measured anew under calm conditions.

Measured again near midnight, after polls, tags, archived teams and channels that few begin in: the version before them and the new one by turns on this computer, four runs of 40 each. The channel with 100,000 messages took 66 to 110 ms before and 77 to 107 ms now (medians), so nothing one could tell from the swings of the computer.

One person with 465 chats of up to eight people, and many pages at once:

| What | Median | Slowest |
| --- | --- | --- |
| Open a chat, answer of the server (20 times) | 80 ms | 97 ms |
| Chat opened in a new tab until the messages stand there (5 times) | 456 ms | 553 ms, the first |
| 10 pages asked for at once, 7 seconds long | 260 ms, 39 pages a second | 356 ms |
| 30 pages asked for at once, 7 seconds long | 765 ms, 42 pages a second | 934 ms |

No request was refused. On 23 December there were 34 to 36 pages a second: the list is read in two steps instead of five now, and only with what it shows. A person sees the newest 500 chats and channels; the list says so when there are more. Letters in the list are drawn after 22 ms (463 rows, measured on 23 December).

What a team has after three years: 550,568 messages in 300 rooms, 1000 files in one channel, 8000 notices, 3000 calls, 200 meetings. Measured on 2026-12-25 with SDK 711f257 and a.cloud 4e3818f9, answers of the server. Everything over 200 ms was mended as far as it lies in Chat:

| What | Before, median and slowest | Now |
| --- | --- | --- |
| Open a chat, a channel, Teams, the files | 90 to 104 ms, 109 ms | the same |
| Activity, Calls, Meetings, Later | 60 to 82 ms, 126 ms | the same |
| Send, react | 30 to 39 ms, 54 ms | the same |
| Search a word written lately | 590 ms, 696 ms | 119 ms, 125 ms |
| Search two words, one of them rare | 4056 ms, 4425 ms | 322 ms, 355 ms |
| Search `from:` and a word | 1088 ms, 1442 ms | 109 ms, 126 ms |
| Search what nobody wrote | 410 ms, 447 ms | 495 ms, 525 ms |
| Search in one channel | 78 ms | 70 ms, 81 ms |
| From one chat to the next, click until it is drawn (24 times) | 194 ms, 260 ms | 163 ms, 191 ms |

A rare word is still over 200 ms: the database reads every message, and an index for parts of words is point 33 of `CORE-REQUESTS.md`.

**What one opening costs**, the same team, measured on 2026-12-25 with SDK 8abe0cf and a.cloud 335dd94, 20 times each, bytes as sent (Brotli). "Queries" is what reaches the database for one answer, once counted, "ours" are those Chat asks:

| Page | Amount | Median | Slowest | Sent | Queries | Ours |
| --- | --- | --- | --- | --- | --- | --- |
| The list of chats | 300 rooms | 120 ms | 136 ms | 11 kB | 268 | 39 |
| A channel | 2000 messages | 118 ms | 149 ms | 12 kB | 245 | 40 |
| An old place in it | | 117 ms | 140 ms | 11 kB | 245 | 40 |
| A reply beside it | | 123 ms | 141 ms | 12 kB | 254 | 43 |
| The files of a channel | 1000 files | 138 ms | 151 ms | 13 kB | 266 | 44 |
| A long chat | 100,000 messages | 129 ms | 152 ms | 13 kB | 256 | 42 |
| Teams | 200 channels | 120 ms | 142 ms | 10 kB | 248 | 41 |
| Activity | 8000 notices | 96 ms | 107 ms | 13 kB | 228 | 21 |
| Calls | 3000 calls | 90 ms | 110 ms | 10 kB | 195 | 20 |
| Calendar | 200 meetings | 86 ms | 108 ms | 9 kB | 220 | 19 |
| Later | 600 kept | 96 ms | 104 ms | 12 kB | 198 | 20 |
| Search a word | 550,568 messages | 171 ms | 196 ms | 10 kB | 240 | 22 |
| Search in one channel | 2000 messages | 110 ms | 126 ms | 11 kB | 180 | 22 |
| Search two words, one rare | 550,568 messages | 432 ms | 620 ms | 11 kB | 221 | 23 |
| Search what nobody wrote | 550,568 messages | 645 ms | 812 ms | 9 kB | 246 | 22 |

In the browser, the whole page anew until its content stands there, 20 times each:

| Page | 1440, median and slowest | 375 with the processor 4 times slower | Calls, of them to Chat | Sent, first time and later |
| --- | --- | --- | --- | --- |
| A channel | 652 ms, 1359 ms | 2211 ms, 2749 ms | 40, 6 | 1016 kB, 28 kB |
| An old place in it | 627 ms, 824 ms | 2081 ms, 2759 ms | 40, 6 | later 27 kB |
| Search a word | 554 ms, 622 ms | 1689 ms, 2025 ms | 34, 6 | later 22 kB |
| Search what nobody wrote | 983 ms, 1290 ms | 2031 ms, 2317 ms | 34, 6 | later 21 kB |
| Activity | 523 ms, 750 ms | 1856 ms, 2334 ms | 40, 6 | later 27 kB |

**What stands out for the core:** five of six queries are not ours. About half of all is `SELECT now() = statement_timestamp()`, asked each time a connection goes back to the pool (`crates/core/src/pools.rs`), and before each query of ours the rights and the schema are read again. The search index at work in the background is counted too, a few queries each time. **Ours, mended:** two queries for a ringing call are one now, on every page. The numbers above are from before that. **Slower than this morning:** the same pages took 90 to 104 ms on the pair before; whether that is the pair or the swing of this computer was not measured by turns.

## 5. Better than Teams

1. A saved message can ring at a chosen time, also in German words.
2. Everyone who has seen a message is named, also in groups with more than 20 people.
3. Search takes `from:`, `in:`, `has:`, `before:`, `after:`, `on:`, `is:` and `-word` together, `the_modifiers_narrow_the_search`.

These three were compared with the help pages only.

## Keyboard, screen reader, bad moments

Run on 2026-12-23. **Keyboard alone:** every control is reached with Tab in the order one reads; sending, editing with the arrow up, reacting with R, the menu of a message with Enter or the menu key, the filter and the way back with Escape work. **Checker for screen readers** (axe, ten pages, 1440 light and dark, 375 light): all faults of ours are repaired, last the colour of code, links without underline, the main area on a phone and the button of the own state; left are the `lang` of the frame, the heading of the page and spoken names in `Calendar`, all of the core (CR 14). The calls and the calling card were checked the same way, declining by key too. Not heard with a real screen reader. **Bad moments:** without a line a message stays with "Send again" and arrives once; empty areas say what comes there; while a surface loads one sees white (CR 14).

**Rights:** on 2026-12-23 a stranger tried 32 requests on a closed channel, its call and a team of others, and a plain member those that belong to the owners. The database was compared before and after each: nothing changed that should not, and no page or search showed the words of the closed channel.

## 6. Open

**Walk of 2026-12-24, as somebody who comes from Teams.** What disappointed, most annoying first:

| What | Now |
| --- | --- |
| Search speaks in codes (`from:`, `has:file`) | from whom, where and when are chosen from lists, the rest by a tap; typed codes still work, `filters of a search are read from its words and written back` |
| Search finds only messages, no people and chats | people and chats stand above the messages, a press opens the chat, `a_name_finds_the_person_only_without_filters` |
| A new message takes three steps: choose, open, write | written and sent in one form (run); the chat opens with it |
| In a chat of two: "Leave conversation", "No topic yet" | gone |
| A ringing call pushes the page or is missing | a card above every page, also in the calendar |
| A call ends when one opens another app | goes on in a small window |
| Files over 20 MB | open, CR 24 |
| Search, saved messages and a new message stand without the list of chats beside them | the list stays, with the column of the kit; on a phone an arrow leads back (run) |
| No presence that sets itself | open, CR 16 |
| No picture and sound | open, CR 15 |

Second walk, through a channel:

| What disappointed | Now |
| --- | --- |
| The tab with the files took none: one had to go back and write a message | a button and dropping share up to 10 at once; two small ones were listed after 0.8 s (run) |
| The menu of a message said "Reply" twice | "Reply" goes below the post, "Reply with quote" sets it off |
| A channel was left as a "conversation" | "Leave channel", "Leave chat" |
| The lists said "Wed" for yesterday, the calls said "Yesterday" | all say "Yesterday" |
| Of two chats pressed quickly the first opened | open, CR 25 |
| On a phone the newest chat did not open: it waited unseen behind the list and counted as open | mended; every chat opens within 0.4 s of the touch (run at 375 px) |
| Two search fields above each other | one, in the bar: "cle", arrow down, Enter opens the chat (run at 1440 and 375 px) |
| Holding a finger on a chat opened it where the browser sends no `contextmenu` (Safari on a phone), so pinning and hiding were out of reach | the menu opens after half a second, a swipe does nothing (run with touch in Chromium, not on a real phone) |
| The round button lay over the last call | the lists of a phone have room below |

Sixth walk, two people on phones (375 px, touch):

| What disappointed | Now |
| --- | --- |
| The buttons over a short message of somebody else stood half outside the screen | they end at the edge of the screen (10 messages in three conversations) |
| A finger on "More" closed the buttons, no menu came | the menu opens; forwarding, a quick reaction and one from the emoji field were run by touch |
| Menus showed keys, the field for a post spoke of Ctrl and Enter | gone where there is only a finger |
| Searching from inside a conversation led to the search of everything, which knows no messages: 0 results | it searches this conversation; "Anywhere" widens it with one touch |
| Whoever took a call still had "is calling" in the bell, for ever | the ringing goes when it is answered or declined, and turns into "Missed call from …" after 45 seconds, `a_call_stops_ringing_by_itself_and_tells_who_missed_it` |
| The list was empty beside a chat whose last message was a file, and showed "Draft:" before a message already sent | the name of the file; the words of the draft |
| "Ben Cole reacted in Ben Cole" | "Ben Cole reacted to your message" |
| Whoever was mentioned in a message with a file got no count and no bell | both, like without a file |
| The choice of notices opened outside the screen | stands under "About and settings"; the menu itself is CR 38 |

From Chat to Teams with the entry on the left (25 December, debug build of chat): 111 to 127 ms, the surface goes on; before, it began anew, 235 to 264 ms. Activity and Calls are views of their own and still begin anew, 220 to 240 ms.

The offers of the search field cost nothing one could measure: 467 channels, changing between them 278 to 295 ms with and 277 to 279 ms without (debug server).

The three points of 24 December, 09:00: after closing a dialog the keyboard was nowhere, now it is back on the button that opened it (four dialogs tried in the browser). Four queries now ask with `= ANY(...)`; none of them read a whole table before, on 300,000 rows both forms used the index (0.25 against 0.09 ms, 8.6 against 8.1 ms). The title that scrolls away waits for the core (CR 27).

Fifth walk, dialogs with the keyboard only: after "Forward" or "Set a status" the keyboard was on the empty page of the chat; now it is back on the message or the button (tried in the browser, changing chats by mouse still works). "Set a status" begins with the words, the presence stands last. "Remind me" and the switcher wait for the core (CR 28).

Meetings with the calendar app: planned, the guest sees it after 0.5 s, called off it is gone there after 1.7 s, no page loaded again. A time somebody only keeps free is shown as "Busy".

Calling a meeting off asks first now, and it is offered on its card in the week and in the list, not only in the details of the chat. Before, one press told everybody, and it was also offered for meetings without a date and to people who may not. A planned meeting is changed from its card, from the list and from the chat: title, people, time, length, repeat and text (run with two people, `a_planned_meeting_is_changed_with_its_conversation_and_only_where_wanted`). Who is no longer invited leaves its chat, too.

Eighth walk (25 December), ada and ben: every line that was only proven by tests, at 1440 px in light. At 375 px in dark a part of them: a named group, pinning, importance, saving, a new team, `@team`, a call that rings. Found: whoever was added to a group or a team was only invited. A group had to be accepted, and an `@team` before the first visit reached nobody new. Now people who are added in Chat are in at once; a program over Matrix still invites. A group could be renamed only with a command, now it has a field. Four unused texts and three unused functions went.

Ninth walk, an update while two people write: the draft from the first load came back and was saved over the newer one (`core-fix/bell`, second patch; 4 letters of 95 are lost now, 45 before). The same happened in Chat alone after going back in the browser; a page now knows which draft is newer. The caret stood before a draft instead of behind it, in five places.

Tenth walk, a broken connection: a first message to somebody was lost when the chat was made and the sending failed, "Write" in the details and in a team said nothing, and a draft that was not saved was never tried again. All three mended; the first message and the draft run in the browser.

A fresh cloud (25 December): each area says what to do first, wide in English and on a phone in German, without an error of the page. An update from 0.2.0 with data and two open pages: 41 tables the same, only the new ones empty; a draft stayed, a message sent from the page that was open before arrived on the other open page.

A chat can be moved to a new section from its own menu (run); before, a new section was only found behind the own picture. The dialogs for a new team, a new section and calling off were run with the keyboard alone: they open in their first field (calling off on "Keep it"), Escape closes them and the keyboard is back where it was.

Seventh walk, the public help read again for what this list did not name: 22 functions added, five of them built at once (chat with oneself, the pinned line, hidden channels, sorted files, the past for new members). The pages were read through a summary, so the wording of Teams may differ in details. Polls and the way back from a forwarded message came after.

Found on the way: a notice of the cloud popped up for each message in the conversation one was just reading, and stayed in the bell. Now a notice leaves after two seconds, only to those who have not read the message, and not at all when it was deleted (run: nothing in the open chat, elsewhere a card after 3 s; `who_has_read_a_message_already_and_nobody_after_a_deletion_hears_the_bell`).

Most costly first: picture and sound (wait for the service, CR 15), sending later (a safety design first), files over 20 MB (CR 24).
