# Review: calendar at 31315a4, 2026-12-23, 11:45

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
