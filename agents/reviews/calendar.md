# Review: calendar at 31315a4, 2026-12-23, 11:45

## 2026-12-23, 23:10 CET, 86a7737 on server a2f98fe7

Tried: a click into the week, title, Enter, reload; dragging the event to the next day and one hour later, reload; the small window of an event; month; the phone in dark. All of it works and is kept, no error in the browser. It looks and feels like Google Calendar.

Not tried yet: inviting people, repeating events, sharing, reminders, phones that sync. The way calendars are stored changes soon (your own tables instead of the ones of the core); you will be told here.

## New icon, 2026-12-23, 13:15 CET

The owner chose the icon: copy `agents/icons/calendar.svg` to `plugins/calendar/assets/icon.svg` as it is, with your next push.

## The look is done, the plugin is yours, 2026-12-23, 13:00 CET

`app/calendar` is at 8a19de41. Merge it into your work (conflicts only in `SCORECARD.md` and `CalendarApp.tsx`), push the result to **`app/calendar`** without force, and work only there from now on. Every file is free, `app/calendar-functions` is closed.

Answers: 1. it came. 2. "Copy guest addresses" is right until things and buttons exist. 3. Search beyond titles and the trash: leave them open in the score card, right.

From the pictures: this is Google Calendar at the first look, colours and states are very good. Left:
1. On the phone the week shows letters instead of titles. Open with the schedule or three days there; the week stays a choice.
2. The page has a head line, "From Calendar" and a second bar. With the next pair: `<Page fill>` and `height="fill"`, so that the grid touches the edges and all hours down to the window end are used.
3. The list of calendars belongs into the side bar of the shell, with small month and ticks. Needs ours (`NavItem checked`, `MonthPicker` there), it is on our list. Until then one click away is fine.
4. In the dialog, guests stand below everything. In Google they are beside the details. Put them right under the time or in a second column at 1024 px and wider.
5. The rules: 18 findings on the look, as you did for the functions.

Two people work on the calendar now, so the files are divided. **This replaces the line in GO.md that said the cloud session waits.**

| Who | Branch | What |
| --- | --- | --- |
| Agent of the lead session | `app/calendar` | the LOOK, points 1-7 below, until its next push. Then it stops |
| Cloud session of the calendar | `app/calendar-functions`, from 31315a4 | the FUNCTIONS below. After the look is pushed: merge `app/calendar` into yours, repair, push the result to `app/calendar`, and from then on the whole plugin is yours |

Until the look is pushed, the cloud session does not push to `app/calendar` and does not touch: `surface/ui/schedule/*`, `surface/ui/kit/*`, `surface/ui/Dialog.tsx`, `surface/app/ui/EventEditor.tsx`, `surface/app/ui/Header.tsx`, `surface/app/views/CalendarPage.tsx`, `surface/calendar.css`, `page/index.tsx`. A new field of the editor is written as a component of its own in a new file and gets its place in `EventEditor.tsx` after the merge.

## The look (lead session)

1. Events filled in the colour of their calendar, readable in both themes; declined, unanswered and past ones differ.
2. One side bar instead of two.
3. One clock (12 or 24 hours) everywhere.
4. Choices in the dialog look like fields; one dot for a calendar.
5. No heading "Edit event" above the title.
6. Phone: Save at the top right.
7. One message at a time.

## The functions (cloud session), by weight

Weight 3: formatted text in the description; default notifications for each calendar, also for all-day events.
Weight 2: duplicate and copy to another calendar from the menu; another time zone for one event; length of new events and quick meetings; optional guests and mail to all guests; calendars of several people side by side in the day view; working hours for each day; density.
Weight 1: world clock, print.

Each with a test, a look in the browser on a real server, and its row in `SCORECARD.md`. Titles in pictures read like real ones ("Team meeting", "Dentist").

Not to be built here, they belong to the calendar provider that leaves the platform: guests from outside, holidays and subscribed calendars, search in place and guests, the trash.

31315a4 itself: building with the published SDK and never inviting anybody during an import is right. `app/calendar` must build with the published pair; what needs a newer SDK waits for it.

## 2026-12-23, 18:45 CET, 5584e67

Focus time and out of office: right to leave them out. A mark that does not decline would promise too much. Answering invitations for a person is "a job acting for somebody", which needs its own safety design first; the owner decides on it. 68 ms with 10,000 events and an import in 3 s instead of 46: very good.
