# Scorecard: Calendar against Google Calendar

State of 2026-12-23. The yardstick is Google Calendar in the browser, as its public help describes it. The number in a line is the page of the help: `support.google.com/calendar/answer/<number>`. Nobody had Google Calendar open beside ours, so nothing here is a measured comparison of speed or looks.

- **Result**: missing, worse, equal, better. "Equal" and "better" stand only where a test or a look in the browser proves that ours works; "unproven" means built, but not proven yet.
- **Weight**: 3 daily, 2 weekly, 1 seldom.
- **Proof**: `tests/…` and `src/…` are Rust tests, `page/…` are tests of the page, `kit …` are tests of the kit in a.cloud, **B** was done in a browser on a real server with the release build.

## Looking

| Function of Google Calendar | Weight | Ours | Proof, or what is missing |
| --- | --- | --- | --- |
| Day, week, month, schedule, 4 days, year (6084644) | 3 | equal | **B** all views at 1440, 768 and 375 pixels, light and dark; `page/logic/state/range.test.ts`, `page/suite/views.test.ts`; one bar holds Today, the arrows, the month and the views, also as entries of the menu on a phone, and a finger swipes from week to week: `kit ui/schedule/swipe.test.ts`, `page/shown.test.ts`, **B** at 1440, 768 and 375; the schedule goes on by scrolling, the month stays at the top: `range.test.ts`, **B** at 1440 and 375 |
| Work week, hiding weekends (6084644) | 2 | equal | **B** key `6`; settings |
| Working hours in the grid (7638168) | 2 | equal | Every day has its own hours, up to three spans, shaded in the grid and used when a time is searched: **B**; `page/logic/state/work.test.ts`, `tests/text.rs`. Invitations outside of them are declined with a message on wish, for people of one a.cloud: `tests/hours.rs`, **B** with two people at 1440 and the setting at 375. A series is declined only when none of its dates fits; a guest from outside answers for themselves |
| Previous, next, today, small month, go to a date (37034) | 3 | equal | **B** `n` `p` `t` `g` |
| Week numbers (6084644) | 1 | equal | **B** in the grid and the small month |
| Second time zone (37064) | 2 | equal | **B** settings; `page/logic/engine/time.test.ts` |
| World clock (37064) | 1 | equal | **B** up to ten cities in the side bar, with the day where it differs |
| Clock changes | 2 | better | The day says that an hour is skipped or happens twice; the help of Google names nothing like it. `page/logic/engine/time.test.ts`, `src/ical/timezone_tests.rs` |
| Several calendars shown and hidden, own colours (37095) | 3 | equal | `tests/people.rs::hidden_calendars_and_settings_belong_to_one_person`, `…a_shared_calendar_has_a_colour_of_its_own…` |
| Search with fields for what, who, where, without, dates (37176) | 2 | worse | In the one search field of a.cloud, hits while typing, by click and by key, in 1440 and 375 pixels: **B**. Title, place, description, guests and single dates of a series, several words in any order, without accents, the nearest first, with the words around the hit: `tests/provider.rs::events_are_found_by_place_text_guest_and_one_changed_date`, `page/logic/engine/matching.test.ts`, looked at 1440 en light and 375 de dark. Still missing: a word that must not occur, and from when to when. |
| Print (41067) | 1 | equal | **B** `Ctrl` `P`: month as weeks, week as columns, day and schedule as a list, the year as months without events; a month printed to PDF was looked at. `page/suite/entries.test.ts` |
| Events filled with the colour of their calendar, open, declined and past ones look different | 3 | equal | Text on every colour has at least 4.5:1 in both themes: `kit ui/theme/contrast.test.ts`, `kit ui/schedule/chip.test.ts`; **B** |
| 12 or 24 hours | 2 | equal | **B** As the language has it, or 12 or 24 hours by choice, everywhere at once and in reminders; `page/logic/schedule/format.test.ts`, `tests/text.rs::settings_are_kept_and_wrong_ones_refused` |
| Dark theme, height of the hours (15240542, 15619910) | 2 | equal | **B** both; "Larger" and "Smaller" in the menu of the view, or the wheel with Ctrl |
| Without a connection (1340696) | 1 | missing | |
| Holidays (13748345) | 2 | equal | **B** with the real services, 0.9 s from Add to the days in the grid: 204 countries, regions and school holidays for 36 of them; "Holidays: Bavaria" at 1440 and 375. `tests/feeds.rs::the_holidays_of_a_region_stand_in_a_calendar`, `::countries_without_regions_come_from_the_other_service`. Nobody becomes busy by them |
| Subscribe to a calendar by its address (13748346, 37100) | 2 | worse | **B** a real public calendar of Google, also from the address of its page, in 0.6 s; 5,000 events arrive in steps, the dialog closes after 1 s; read again every 3 hours, a failure is said in the list and the old events stay. `tests/feeds.rs`. Worse: only Google, Outlook and the servers an administrator enters, not any address; guests and reminders of a subscribed event are left out |
| Birthdays | 1 | missing | Needs Contacts |
| How the time was spent (10738043) | 1 | equal | **B** a week or a month, by calendar or by colour, with others, beside the working hours, overlapping events counted once; `page/logic/state/spent.test.ts`. |

## Writing

| Function of Google Calendar | Weight | Ours | Proof, or what is missing |
| --- | --- | --- | --- |
| Create by click or by dragging in the grid (72143) | 3 | equal | **B** |
| Quick entry with more options (72143) | 3 | equal | **B** |
| Day, time, place, people and repeating read from one sentence, English and German | 2 | better | The end of a series too, by day or by number of times: `page/logic/nlp/repeat-end.test.ts`. The help page for creating events describes fields, not sentences. `page/logic/nlp/parse.test.ts`; **B** |
| Move and change the length by dragging (72143) | 3 | equal | **B**, taken back with `z` |
| Move and change the length with the keyboard | 1 | equal | **B** `shift` and arrows by 15 minutes or a day, `alt` `shift` and arrows for the length |
| Undo (37034) | 3 | better | Every change can be undone and redone, also of a series; an undo never overwrites what somebody else changed since. Until 2026-12-27 only the last change of an event could be undone, now several one after the other: `tests/undoing.rs`, **B**. `tests/events.rs`, `page/logic/state/store.test.ts`; **B** |
| Title, time, all day, place, text, colour, busy or free, visibility, notifications (72143, 34580) | 3 | equal | **B**: bold text, notification and guests saved and read again after a reload, a question before changes are thrown away. `tests/text.rs`, `page/logic/text/rich.test.ts` |
| Repeating with interval, days, end (37115) | 3 | equal | **B** every week on two days, ending after three, changed to every day later; `tests/events.rs::a_series_gets_another_rule_with_an_end`, `page/logic/state/repeat.test.ts` |
| This, following, all (37115) | 3 | equal | `tests/events.rs::one_day_of_a_series_is_moved_and_the_rest_is_split_off`; days that were changed or removed move along with their series: `tests/series.rs`; **B** |
| Length of new events, quick meetings (19029742) | 2 | equal | **B** with the key `c`, from a sentence and with a click in the grid; `page/logic/state/reminders.test.ts` |
| Duplicate, copy to another calendar | 2 | equal | **B** both, from the menu of the event, opened for changes before it is saved. `page/logic/state/editorDraft.test.ts` |
| Move to another calendar (72143) | 2 | equal | `tests/events.rs::an_event_moves_to_another_calendar`; together with a new time in one save, one date of a series too: `page/moved.test.ts`, **B**; also into one somebody else has shared, and back with undo: **B**, `tests/provider.rs::an_event_moves_only_into_a_calendar_one_may_change` |
| Other time zone for one event (37064) | 2 | equal | **B** 9:00 in Tokyo saved, shown with both clocks; a flight that starts in Tokyo and ends in Los Angeles, read again after a reload. `tests/zones.rs`, `page/logic/state/editorDraft.test.ts` |
| Trash, restoring for 30 days (37113) | 2 | worse | **B** at 1440, 768 and 375, light and dark, English and German: deleted, seen in the trash, restored, emptied, and the message without a connection. Also what a phone deletes, and only for who may change the calendar: `tests/keeping.rs`. Worse: single dates taken out of a series do not stand there, only Undo brings them back |
| Files at an event (72143) | 2 | equal | From the device, several at once, or from Files; 40 MB from Files in 3.3 s. Whoever sees the event opens them, with one click: **B** added, saved and downloaded at 1440, 768 dark and 375 in German. Who sees only "busy" gets nothing; a guest opens them from the own calendar; a file no event holds goes after 40 days: `tests/attached.rs`. A guest outside this a.cloud does not get them |
| Video call, rooms (72143) | 2 | missing | A meeting whose address stands in the place, the links or the text gets a "Join" button in the card and in the reminder: **B** in both; `page/logic/ui/meeting.test.ts`. Making a new call and rooms are missing |
| Tasks (9901136) | 2 | worse | **B** at 1440, 768 and 375, light and dark, English and German: written as a sentence with day, time and repeating, ticked in the list, the grid and the schedule, moved by hand and by key, changed, deleted, taken back; empty, failed and loading; 0.2 to 0.4 s until another open window has it. They are `VTODO` in the calendars, so a phone reaches them over CalDAV; a time rings; a repeating one goes on to its next date: `tests/tasks.rs`, `src/ical/task.rs`, `page/logic/state/taskStore.test.ts`, `taskTimes.test.ts`. With 10,000 tasks the list takes 50 to 57 ms, 74 the first time, and shows the 500 due first. Worse: only the next date of a repeating task stands in the grid; no tasks below tasks, no own order, no star; the search shows title and description, tried by key; not tried with a real phone |
| Focus time, out of office, working location (18616218) | 2 | missing | |
| Appointment pages (10729749) | 1 | missing | |

## With others

| Function of Google Calendar | Weight | Ours | Proof, or what is missing |
| --- | --- | --- | --- |
| Invite people and see their answers (37161) | 3 | worse | No groups: the platform does not tell who is in one, see [CORE-REQUESTS.md](CORE-REQUESTS.md). People of this a.cloud: `tests/people.rs::a_guest_is_found_invited_and_answers`. Without any mail server too, also under an address the mail app gave, and the card of the mail app answers directly: `tests/reached.rs`, not yet tried side by side with Mail. Guests from outside by email, with changes, cancelling and their answers: `tests/invitations.rs`; **B** between two invented mailboxes of one server, the answer stood on the open page after 4 s. An answer sent from the address of another a.cloud counts with the secret of that guest: `tests/proof.rs`, **B** between two servers, see below. Since a.cloud 805397b1 the app reads no mail: the mail app hands answers over (`arrived`), which it does not do yet; until then the file of an answer is imported: `tests/invitations.rs::whoever_has_no_mail_app_enters_an_answer_by_its_file`. Not tried with the mail programs of others |
| Answer an invitation from outside (37135) | 3 | worse | `invitation` and `respond` for a mail app, which still has to draw them; later changes and cancelling follow by themselves: `tests/invited.rs`, **B** from a second app, 11 to 35 ms to read and about 100 ms to answer. Google puts invitations into the calendar before they are answered |
| Undo an invitation | 2 | unproven | Undo within 30 seconds calls the email back, so the guest never hears of a slip: `tests/invitations.rs::undo_calls_the_mail_back_while_it_waits_and_cancels_it_afterwards`, **B**. What Google does was not looked at |
| Optional guests, what guests may do, mail to all guests (37161) | 2 | worse | **B** a guest made optional, saved and shown. The organizer says whether guests may invite others and whether they see each other; the server holds to it, a hidden guest stands neither in the copy of another nor in the mail to one: `tests/forward.rs`, **B** with two people. With leave of the organizer guests change the event for everyone, on one date, from one date on or on all, and take it back with Undo; nobody gives themselves the leave, speaks for others or takes the organizer away: `tests/by_guest.rs`, **B** with two people at 1440 light and dark, the editor at 375 in German. Guests by mail do not hear of a change a guest made, the page says so. The time by keys on one date with Undo, by drag from one date on, the guest list on all dates: **B** at 1440; the time in the editor at 375, dark, German. A message to all guests: a notice for people here, an email for those outside, one each when they may not see each other; guests write too: `tests/writing.rs`, **B** from the organizer at 1440 and from a guest at 375, dark, German. Worse: 200 letters and no attachment, as a notice holds no more |
| Guests from outside are suggested again | 2 | equal | **B** three letters show whom one has invited before, kept by the calendar itself: `tests/offered.rs`. People from Contacts come with them, whoever has an account here only once and as a person: `tests/offered.rs::people_from_contacts_are_offered_once_and_whoever_is_here_as_a_person`, **B** with both apps side by side. Without Contacts the rest stays |
| Answer yes, no, maybe (37135) | 3 | equal | `tests/people.rs::a_guest_is_found_invited_and_answers`. For one date of a series or for all, from the page, from a phone and to an organizer outside, and it stays when the organizer changes the series: `tests/dav/dates.rs`, **B** with two people, German, dark, 375 pixels. Until 2026-12-24 an answer counted for the whole series only, and this line was too kind. From one date on too: the earlier dates keep their answer, or stay open, and the organizer hears of it once: `tests/following.rs`, `page/logic/state/following.test.ts`, **B** with two people; 157 ms for a daily series after a year. Missing: "this and following" for an organizer outside; and of more than 200 earlier dates only the last 200 keep their answer |
| Note with the answer, propose another time, forward (37135) | 2 | worse | A note to an organizer by mail, and the note of a guest by mail beside their name: `tests/invited.rs::a_note_goes_with_the_answer_and_stays_with_ones_own_event`, `tests/invitations.rs::a_note_of_a_guest_is_seen_by_the_organizer_and_by_no_other_guest`; **B** from a phone in German to the open page of the organizer. Between people of one a.cloud too, and no other guest reads it: `tests/dav/scheduling.rs::a_note_reaches_the_organizer_and_no_other_guest`, **B** with two people. Another time: a guest picks day and start, the organizer takes it with one click, no other guest sees it: `tests/dav/scheduling.rs::another_time_reaches_the_organizer_alone_and_ends_when_the_meeting_moves`, `page/logic/state/proposal.test.ts`, **B** from a phone in German to the open page of the organizer. To an organizer outside it goes in words. The proposal of another program: `tests/invitations.rs::another_time_from_another_program_stands_at_whoever_sent_it`, with a file written by hand, not one of Google or Outlook. One date of a series too: `tests/dav/dates.rs::another_time_for_one_date_reaches_the_organizer_on_that_date`. Passed on: a guest invites others here in the name of the organizer, who hears of it and can forbid it, and a made-up copy opens no door: `tests/forward.rs`, **B** with three people at 1440, 768 and, in German, 375. Whole days are proposed as days, the same in every time zone, also in the mail to an organizer outside: `tests/days.rs`, `page/logic/state/proposal.test.ts`, **B** from a phone in German, taken by the organizer with one click. Missing: passing on to a mail address |
| An event called off by its organizer (37113) | 2 | worse | **B** with two people: struck through at the guest, no answer asked for, gone with one click; it counts neither as busy nor for time spent, print or the day ahead: `tests/ahead.rs::the_day_ahead_has_no_cancelled_events`, `page/suite/entries.test.ts`. Google takes it away from every guest by itself; ours stays until that click, so that one sees what was called off |
| Free times of up to 50 people, suggested times (6294878) | 2 | equal | **B** one stripe per person in the grid; the editor says under each guest whether that time is free, maybe busy, busy or not shared, tried with two people (`page/logic/state/guestTimes.test.ts`); `page/logic/engine/availability.test.ts`. Rooms are missing |
| Calendars of several people side by side in the day view (6294878) | 2 | equal | **B** with two people: a column each with working hours, a click makes an event with everybody as guests, whoever does not share is named so and never counted as free; `page/suite/besideEachOther.test.ts`, `myBusy.test.ts` |
| Share with people and groups: busy, see, change, manage (37082) | 3 | equal | **B**; `tests/people.rs`. With everybody who can sign in by one switch, at first only free or busy: `tests/people.rs::a_calendar_is_shared_with_everyone_and_taken_back`, **B** with two people, it came and went on the open page. It is offered to everybody and stands in the list of whoever ticks it, as in Google; who was named before keeps it: `tests/people.rs::a_calendar_for_everyone_is_offered_and_stands_only_in_the_lists_that_took_it`, **B** with two people, at 1440 dark and 375 in German. Publishing it to the world is a line of its own below |
| Private events are only busy for others (34580) | 3 | equal | **B** with two people; for free and busy only: `tests/people.rs::whoever_sees_only_free_and_busy_learns_no_titles` |
| Whoever loses a calendar no longer sees it | 3 | equal | **B** gone from the open page without a reload. Server: `tests/people.rs::a_shared_calendar_is_changed_only_with_the_right_and_only_while_shared`; open page: `tests/around.rs::whoever_gets_or_loses_a_calendar_sees_it_on_the_open_page` |
| Two people change one event at once | 2 | unproven | Different fields both stay; where both changed the same one the later wins, and the editor says that somebody changed the event. When saving is refused, or the network is gone, "Open again" brings back everything that was written, in the editor and in the small card: **B** with two people and offline; `page/logic/views/keptWords.test.ts`. Google's public help does not say what happens there; a school's guide says that only one of two changes is saved, too little to compare with |
| Losing the right while editing | 2 | unproven | The words stay, a notice says so, and saving makes a new event at home; the shared event is untouched: **B** with two people; `page/logic/state/rescue.test.ts`, `store.test.ts`. What Google does was not looked at |
| Invite by writing the name in the title | 2 | unproven | Found while typing, invited only when the card shows the person; with several of one name nobody is invited until the full name stands there: **B**; Google's help (72143) only tells of a field for guests, whether it reads the title was not seen; `page/logic/state/named.test.ts`, `page/logic/nlp/parse.test.ts` |
| Public calendar, embedding, a link others subscribe to (37083, 41207) | 1 | missing | |
| Give a calendar or an event to somebody else (78739) | 1 | missing | |

## Notifications and settings

| Function of Google Calendar | Weight | Ours | Proof, or what is missing |
| --- | --- | --- | --- |
| Several notifications per event, default for each calendar, also for all-day events (37242) | 3 | equal | **B** a calendar with its own, taken by a new event with a time and by one of a whole day; `page/logic/state/reminders.test.ts`, `tests/text.rs::an_all_day_event_reminds_in_the_morning_of_its_day` |
| Notification while the page is open, on the desktop, snooze (37242) | 3 | worse | **B** a card on the open page that leads to the event, is put off for 5 minutes or until the start, or dismissed; `page/logic/state/due.test.ts`. It comes with the full minute, and the tab of the browser is named after the event until it is put off or dismissed, so it is seen from another tab. The bell of a.cloud rings too, in the language of the reader, and shows a card as well, so the same reminder stands on the page twice (`CORE-REQUESTS.md`); `tests/around.rs::a_reminder_leads_to_its_event`. Nothing on the desktop while the page is closed |
| Notification by mail, changes per calendar (37242) | 2 | worse | For every calendar one chooses whether to hear of events others add, change or remove, and of answers. Nobody hears of an event they may not see, and one's own reminder is no news: `tests/news.rs`. **B** with two people: the notice came in the bell and opened the event. Whether a notice also goes out by mail is up to a.cloud, for all apps alike; it has no such setting yet. Missing too: the plan of the day by mail |
| Keyboard shortcuts (37034) | 2 | equal | The same keys. **B**; `page/page.test.ts` |
| Loading and failing | 1 | unproven | A bar while loading, a notice with a way to try again when it fails, and never "no events" before the answer is there: **B** in three sizes; `page/page.test.ts`. What Google shows was not looked at |
| Keys stay out of open dialogs | 1 | unproven | Settings, date, new calendar and shortcuts open, then `c` and `m`: nothing happens behind them: **B** |
| Import and export (37118) | 2 | equal | `.ics` and `.csv` as Google writes it, also with days first; a second import changes instead of doubling, bad rows are counted, zones of Outlook are understood: **B**; `page/logic/data/csv.test.ts`, `tests/files.rs`; **B** all own calendars in one `.zip`, opened with another program; `tests/files.rs::all_own_calendars_come_in_one_file_with_names_of_their_own` |
| Phones and other programs over CalDAV | 2 | equal | The app answers them itself: `tests/dav`. **B** on server `873c51e5` with a script that speaks as a phone: signing in with an app password, the password of the account refused, inviting somebody here and somebody outside by mail, the answer of the guest at the organizer. No real phone was used |
| Languages (6084644) | 2 | worse | English and German. `page/logic/messages/messages.test.ts` |
| Every window by click and by keyboard | 2 | unproven | New calendar, its name, its notifications, deleting it, settings, date, the question about a series, leaving with changes, sharing, guests and the list of keys, each once by click and once by key; the focus goes into the window and back to the calendar: **B** on server `a2f98fe7`; `kit remote/host/commands.dom.test.tsx`, `kit remote/host/people.dom.test.tsx`. What Google does was not looked at |
| Screen reader | 2 | unproven | Names and announcements are built; a script found no control without a name in five views, five dialogs and the editor, English in 1440 and German in 375 pixels; the card is named when it opens and the focus returns to the event: **B**. axe-core over five views, six dialogs, the editor and the card, light, dark and 375 pixels in German: no fault of contrast, names or roles; what is left is that a day's name does not repeat the events inside it, which have names of their own. Nobody has listened to it |

## Speed

Measured on 2026-12-23 on a Mac under load (load average 15 to 30): server in release build without link-time optimisation, 10,000 events in one calendar, time until the answer of the server.

| Request | Time |
| --- | --- |
| Week | 22 to 26 ms, single requests 93 and 117 ms |
| Day | 28 ms |
| Schedule | 34 ms |
| Month | 47 ms |
| Year, events per day | 84 ms |
| Import of 10,000 events | 2.4 s in 9 requests |

In the browser on the same machine, so without the way through a network, with the same 10,000 events, scripts already in the cache of the browser, load average 16, 8 times each:

| Step | Time |
| --- | --- |
| Opening the page until the grid stands | 157 to 179 ms |
| Opening the page until the events stand | 194 to 266 ms |
| Next week until its events stand | 37 to 78 ms |

A full calendar, 2026-12-27: 2,000 events in a year over 12 calendars, 39 of them in the week shown. The page with the kit 0.106.0 at 1440 pixels, a Mac that was busy with other builds (load 40), seven times each, from the press until the picture has changed:

| What | Median | Longest |
| --- | --- | --- |
| Opening until the week stands | 499 ms | 737 ms |
| Opening with an empty cache | 618 ms | 1,194 ms |
| Next week, previous week | 47 ms | 50 ms |
| 16 weeks on, one press each | 44 ms | 51 ms |
| Week to month | 57 ms | 63 ms |
| Month to week | 48 ms | 54 ms |
| Next month | 45 ms | 49 ms |
| Opening the card of an event | 42 ms | 46 ms |
| Opening the editor | 44 ms | 53 ms |
| Saving, until the panel has gone and the event has changed | 43 ms | 47 ms |
| Saving, until the server has answered | 80 ms | 263 ms |
| Hiding a calendar | 40 ms | 45 ms |

Measured again on 2026-12-23 after look and functions came together, on Linux with 4 processors without other load, server in release build without link-time optimisation, 10,000 events in one calendar. Answer of the server as the browser saw it:

| Request | Median | Slowest |
| --- | --- | --- |
| Week, 12 requests | 46 ms | 67 ms |
| Day, 6 requests | 50 ms | 56 ms |
| Month, 19 requests | 57 ms | 65 ms |
| Schedule, 12 requests | 57 ms | 74 ms |
| Year, 6 requests | 29 ms | 42 ms |
| Search while typing, 14 requests | 62 ms | 76 ms |

Opening the page until the events stand: 476 to 671 ms, 5 times. Import of the 10,000 events: 46 s, much slower than the 2.4 s on the Mac; 3,000 events took 6 s, so about 2 ms each, spent in the answers of the server. The page says how far it is.

Measured a third time on 2026-12-23 with server `9628b4f1` and SDK `d71ddcb`, same machine, same 10,000 events:

| Step | Median | Slowest |
| --- | --- | --- |
| Week, 12 requests | 45 ms | 63 ms |
| Day, 6 requests | 47 ms | 51 ms |
| Month, 19 requests | 51 ms | 67 ms |
| Schedule, 12 requests | 44 ms | 63 ms |
| Year, 6 requests | 26 ms | 27 ms |
| Search while typing, 14 requests | 50 ms | 68 ms |
| Opening the page until the events stand, 6 times | 583 ms | 987 ms |
| Import of 10,000 events, twice | 2.3 and 2.8 s | |
| All own calendars in one `.zip`, once | 562 ms | |

Measured a fourth time on 2026-12-23 with server `7d7c1397` and SDK `8e4924b`, same machine, same 10,000 events:

| Step | Median | Slowest |
| --- | --- | --- |
| Week, 12 requests | 42 ms | 60 ms |
| Day, 6 requests | 43 ms | 45 ms |
| Month, 19 requests | 45 ms | 54 ms |
| Schedule, 12 requests | 45 ms | 52 ms |
| Year, 6 requests | 20 ms | 27 ms |
| Search while typing, 14 requests | 46 ms | 78 ms |
| Opening the page until the events stand, 6 times | 573 ms | 582 ms |
| Import of 10,000 events, once | 2.8 s | |

The schedule goes on while one scrolls, to a year in 4 steps, measured with the same events: each request 49 to 63 ms, the longest frame of the page 41 ms with 916 rows.

The import is no longer slow. What made it 46 s before was not found; since then the server is newer and the import invites nobody.

Measured a fifth time on 2026-12-24 on the own tables of the app, server `873c51e5` and SDK `871c1bf`, same machine, same 10,000 events:

| Step | Median | Slowest |
| --- | --- | --- |
| Week, 12 requests | 59 ms | 69 ms |
| Day, 6 requests | 52 ms | 55 ms |
| Month, 19 requests | 67 ms | 90 ms |
| Schedule, 12 requests | 60 ms | 68 ms |
| Year, 6 requests | 22 ms | 22 ms |
| Search, 2 requests | 61 and 74 ms | |
| Opening the page until the events stand, 4 times | 619 ms | 620 ms |
| Import of 10,000 events, and the same again | 3.4 and 3.9 s | |
| A phone asks for a month with 837 events | 45 ms | 46 ms |
| A phone asks what is new, nothing is | 27 ms | 28 ms |
| A phone reads all 10,000 names for the first time | 133 ms | 133 ms |

Slower than on the storage of the core, which was compiled for the machine: a week takes 59 instead of 42 ms in the browser. All calendars are read with one statement now; before that a week took 71 ms, at worst 101. Repaired on the way: the import failed as a whole above about 1,100 events in one part, and the year with 10,000 events broke off, both at the limits of the server for one request.

### Clicks for the main tasks

Ours were counted by a script in a real browser on 2026-12-23. The other column counts the clicks that the public help pages of Google Calendar tell people to do (72143, 37095, 37082, 37161, 37115); Google Calendar itself was not opened, so there may be shorter ways, and seconds could not be compared.

| Task | Here | Google, by its help |
| --- | --- | --- |
| Create in the grid | 1, then the name and Enter | 2 |
| Change the name of an event | 2, then Enter | 3 |
| Every week | 0: `c`, "Choir every Monday 7pm", Enter | 4 |
| Invite somebody to a new event | 1: "Lunch with Ben Sample", Enter | 2 |
| New task | 0: `q`, "Call the dentist tomorrow 9:00", Enter; shown after 30 ms | not looked up |
| New calendar | 2 | 3 |
| Share a calendar | 3 | 4 before the name can be written |
| Move, find, undo | 1 each | not looked up |
| Delete | 2, or 1 and the key Delete | not looked up |

On server `805397b1` and SDK `4413667`, measured inside the page itself, 7 times each: 662 ms right after the first visit, 661 ms later (599 to 742). Week 62, day 56, month 72, schedule 68, year 26 ms in the middle. The older numbers for opening come from a script that asks at most every 500 ms and may be too high.

On server `52ea6e80` and SDK `9e4384e`, with one bar, measured the same way: 768 ms right after the first visit, 610 ms later (574 to 797).

First visit without a cache, three times each, until the events stand: 0.7 s, with 9 Mbit/s and 40 ms 2.0 s, with 1.6 Mbit/s and 150 ms 8.0 s, for 1,148 KB. 246 KB of that are the grid and 153 KB the page, which the core sends uncompressed (`CORE-REQUESTS.md`).

Not measured: seconds per task against Google.

Checked on 2026-12-24 with server `f8849ccf`: 7,000 invented events, a file of 1.9 MB, came in without one skipped and went out again as one whole file with all 7,000. Six calendars ticked at once, with 0, 120 and 250 ms between the clicks, all stand as ticked after opening the page again; with 0 ms some were lost before.

## The first ten disappointments of somebody from Google

Walked on 2026-12-24 on server `5aec211c`, every line tried in the browser:

| What disappoints | State |
| --- | --- |
| A right click on an event did nothing | repaired: edit, duplicate, copy, colour, delete, in the grid and in the schedule |
| A double click only showed the card | repaired: it opens the editor |
| The wheel did nothing in the month | repaired: one notch or one swipe is one month, `kit ui/schedule/wheel.test.ts` |
| "10:00 AM" in the month left no room for the title | repaired: "10am", `page/logic/schedule/format.test.ts` |
| The time in the small card could not be clicked | repaired: it opens the editor |
| An export took a window and a second click | repaired: the file is saved at once, in half a second |
| No birthdays | needs Contacts |
| Guests from outside get no invitation | repaired: an email with an invitation, answers come back by themselves |
| No tasks beside the events | repaired: a list beside the grid, key `q` |

A series was walked too (**B**): one, the following or all of its events moved, renamed, deleted, copied and taken back. Found there and repaired: "every 1 days". Another walk found that "30. Dezember 15 Uhr" was read as the year 2015 and the event was gone without a word; repaired, also for "30.12.", "15.30 Uhr" and "Dec 30 15-16" (`page/logic/nlp/clock-words.test.ts`), and a day of another year is now always shown with its year.

On a phone the card of an event opened below the finger and was cut off at the edge, so that "Yes", "Maybe" and "No" could not be reached for the lower half of the screen; now it stands at the lower edge and the answers stay in sight (**B** at 375 pixels, `kit ui/schedule/cardSpot.test.ts`).

Found later on the same day and repaired: a calendar can be shown alone, and all of them again with one click (**B**); an event with the address of a call had only the bare address, now it has "Join" (**B**). In the month a click on the number of a day or on "3 more" opened a new event, because the grid took every press for itself; now the number opens the day, and "3 more" lists the events of that day in place, from where each opens its card (**B**). `E` and `Delete` took the event selected before, not the one with the focus; now the focus goes first, also in the schedule (**B**).

## The round before the release

**A fresh cloud**, only Calendar, no mail server, no data: it opens without a word of a missing app, and says how to start, with a file to choose. **B** at 1440 in light and dark, 375 in German.

**The update** from 3.0.0 (commit 5c67958e, SDK 0.87.0) to 3.4.0 over 400 events, with series, alarms and guests: the sum over all events is the same before and after, the open page took the new version by itself, and an event made there was still there after loading again (**B**).

**Without a mail server**: invited, accepted, moved, declined, deleted, taken off the calendar, by two people, **B** at 1440 in English and German; the invitation stood at the guest after 0.4 s.

**The search in place, description and guests** (2026-12-25, server 4e3818f9 in release build, 10,028 events, each with a place, 700 letters and a guest, 12 times each): one hit 44 ms, none 45 ms, 50 hits 59 to 85 ms, the slowest 93 ms. Events from before are read once more, 500 a minute, in a job of its own: 2,000 at once ended the job that reminds, "budget exhausted: fuel"; until then they are found by their title.

**Beside the real Mail** (2026-12-25, `app/mail` 0.8.5 with Calendar in one a.cloud, `platform2/services` and 4e3818f9 joined locally, no outgoing server): an invitation from outside sent over port 25 stands in Mail with Yes, Maybe, No and is not in the calendar before the answer; after Yes it is, a change moves it and asks again, calling off strikes it through, **B** at 1440. Found: Yes was refused, because the answer could only leave through the core. `dates::answer` gives the letter to Mail instead: `tests/reached.rs::without_a_mail_server_whoever_asks_gets_the_answer_to_send`; with a trial change in Mail it left from the address of the invited person. A change reaches the calendar only when Mail is opened. Still not possible: inviting somebody outside from Calendar when only the Mail app can send.

**Half written and left**: with words in the quick entry, the editor or a changed setting, another app opened from the menu asks first, and Cancel keeps every letter; the export from changed settings and an empty calendar ask nothing: **B** at 1440. No test stands for it, the page has none that draw it.

**The patches of the others together with Calendar** (2026-12-25, `platform2/core-fixes` ac2ea981 with `core-fix/bell`, `bell-update`, `unsaved` 0001 and 0002, `search-ready`, `keys` 0003, `agenda` and `way-back`; release build, Chromium):

| | 4e3818f9 | With the patches |
| --- | --- | --- |
| `bell`: the request for the notices, six pages | 54 to 73 ms | 8 to 12 ms |
| `search-ready`: Ctrl+K a second time, from the search of the page to that of the cloud | 322 ms, the four letters typed meanwhile are lost | 20 ms, all letters there |
| `unsaved` 0001 with `bell-update`: an update of Calendar while an event is half written, three runs | the words are gone after 55 s | still there after 80 s; the new page comes about 0.5 s after Save |
| `agenda`: the day on the start page, seven thousand events in the calendar | nobody asks | 39 to 47 ms |
| `bell` 0002: settings changed, then an update of Calendar while the page is open, one run each | the new page shows the old settings, and a Save there would bring them back | the settings as saved |
| `way-back`: from the start page to an event at 375 and back | not tried | one step back stands on the start page |

All eight lay on one another without a conflict, and later eleven, with `bell` 0002 in place of `bell-update` and with `words`, `panel-back` and the server part of `installed`: the runs of this table, of leaving and of the start page again, all right. The last three change nothing Calendar uses. Inviting, answering, moving by key and by drag, Undo, calling off and messages between two people went as before (tried with the first five).

**Corrected**: an earlier round here said the event stands after Save. It did not: it counted events of older runs, and without `bell-update` the page heard of no update at all. In truth the renewed page cut off the save on its way and the event was lost, because the editor closes before the server has answered. Mended in Calendar: every write on its way counts as unsaved until its answer is there (`page/logic/host/keeper.test.ts`); three of three runs then have the event in the database.

**The day ahead**, asked for by `agenda` for the first time, had three faults, each red first in `tests/ahead.rs`: a whole day came with a time and, east or west of UTC, on the wrong date; declined events stood there; a changed date of a series had the title of the series. An event without a title was left out by the start page and is now named so. **B** at 1440 in English and 375, dark, German. At most 20 entries, so on a day with more the late ones are missing.

`failed-visits` and `writing`, which came later, are only read: Calendar saves with `useCall`, which has said `failed` all along, and says `unsaved` for its own drawing, as `writing` asks. Tried instead what they are about, on 4e3818f9 at 1440: the connection broken and an answer 500 while an event is saved. The change is taken back, "Open again" stands for a minute and brings every word back, Save then works, and leaving in that minute asks first (new, it did not before): **B**.

Not tried: `keys`, as Calendar has no table, no new row and no `SearchField` in a form; `unsaved` 0002, as it has no shared text; Firefox and WebKit.

**The code**: about 350 lines nobody used are gone, found with the TypeScript language service, and importing a file has one way instead of two.

**The secret of an invitation between two real servers**: two a.cloud on this machine, each with its own database and Calendar, admin@lab.test and bea@two.test. The mails were taken from the outbox of one and handed to `arrived` and `respond_to` of the other by a small test app in place of Mail, as no mail server here may be reached without encryption. **B** on both sides:

| Handed over | Result |
|---|---|
| The invitation, answered with yes | stands at Bea, and the answer carries the secret |
| The answer with one wrong character in the secret | refused, still "No reply" |
| The true answer, from another address of Bea | entered, "Accepted" |
| A change with a wrong secret, or the true one from a stranger | refused, nothing moves |
| The true change of the organizer | entered |
| The end with a wrong secret, then the true one | refused, then "Cancelled" |

**Found with it and mended**: a guest inside a.cloud got no reminder at all, one from outside got 23:30 the day before for a whole day, and declined events went on ringing (`tests/alarms.rs`, five tests).

**Speed** with 40,000 to 50,000 events in one calendar, about 1,000 of them endless weekly series, measured in the browser from the request to the last byte:

| What | Before | After |
|---|---|---|
| Open until events are seen | 750 to 840 ms | the same |
| One page of events | 52 to 157 ms | the same |
| The year | failed, too much for one request | 8 requests of 97 to 151 ms |
| Search | 59 ms | 50 ms |
| Save, undo | not measured | 46 ms, 51 ms |
| Import of 20,000 events | failed, then the page was stopped by a.cloud | 17 to 24 s |

The import failed twice over: summer time was searched for day by day for each event, now in steps of five days, the same as day by day for every zone from 2000 to 2034 (`src/ical/timezone_tests.rs`); and every part made the page ask four times more, until a.cloud stopped it for more than 60 calls in 10 seconds. Now the page waits before that (`page/pace.test.ts`).

## The largest gaps

1. A notification comes only while a.cloud is open in the browser, and then twice.
2. The search has no fields for a word to leave out and for dates.
3. Answers by email need the mail app to hand them over.
4. Groups cannot be invited, and invitations from outside do not come into the calendar by themselves.
5. No birthdays; calendars can be subscribed only from Google, Outlook and servers an administrator has entered.
