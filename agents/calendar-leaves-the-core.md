# The calendar leaves the core

Your app becomes the only owner of calendars: its own tables, its own sync for phones and computers, no line about events left in a.cloud. The owner of a.cloud wants this most of all.

## Who does what

| You (`app/calendar`) | Lead (`lead/calendar-storage`) |
| --- | --- |
| Put every access to events and calendars of the core into **one** module behind plain functions. You have it already: `src/provider/`. Keep everything there, and look whether something of `acloud::collections` still shows through its types. | Tables for calendars, events, shares and changes, and the functions of that module on top of them. |
| Tests for that module that say what it does for a person, not how the core does it, so that they stay when the inside is exchanged. | CalDAV: answers the paths below with `#[acloud::serve]`. |
| Invitations by mail, answers, reminders and shared calendars through the general parts (mail, notices, jobs, people), listed with what is missing in `CORE-REQUESTS.md`. | Moving the invented test data, speed, removing the core code. |

Start now, it needs nothing new. Write no CalDAV and no tables. Tell in `STATUS.md` when the module stands and which functions it has; the lead then exchanges the inside.

## What the app offers to other apps

Meetings of Chat stand in the calendar. No bridge in a.cloud for that: **the calendar app offers functions, other apps call them** (SDK guide, README, "Calling another plugin"), as plain fields without iCalendar text, always for the person who asks. Chat asked for these first (its request 29); make them general, so that Mail, Projects and Contacts can use the same:

| Function | Given | Answer |
| --- | --- | --- |
| `between` | from, to | uid, title, place, guests, start, end, whole day; series as single dates; own and shared calendars |
| `plan` | key of the asking app, title, text, place, time zone, start and end in local time, repeat, guests | nothing; the same key again changes the event instead of doubling it |
| `cancel` | key | whether there was one; the guests are told |

- Two apps never see or change each other's keys: the key belongs to the app that calls.
- An event tells when dates of a person change, so that others draw anew.
- The app that calls declares the calendar as **optional**. Without it, it hides the dates and goes on.
- Calendar builds and tests this now, on the storage of today. Chat changes `src/datebook.rs` at once against the table above, with a stand-in in its tests, and does not wait for Calendar. `acloud::collections` for calendars goes away.

## What the app answers in the end

- Paths: `/.well-known/caldav` leads to `/remote.php/dav/`; `/remote.php/dav/calendars/{user}/`, `{calendar}/`, `{calendar}/{object}.ics`, `inbox/`, `outbox/`. A shared calendar is `{uri}_shared_by_{owner}`. The calendar `personal` exists on first use and cannot be deleted.
- Limits: 100 calendars, 1 MiB for an event, 50,000 events in a calendar.
- Methods: PROPFIND, PROPPATCH (name, description, colour, time zone), MKCALENDAR, MKCOL, GET, HEAD, PUT with `If-Match` and `If-None-Match`, DELETE, COPY and MOVE between own calendars, POST to the outbox for free times.
- Reports: calendar-query, calendar-multiget, sync-collection.
- Proven today by `crates/dav/tests/dav/caldav*.rs` and `crates/core/tests/it/{collections*,calendar_*}.rs` in a.cloud. The same proofs have to hold for the app; the core code does not wait for them.

**No transition.** Nobody has a.cloud installed yet, so nothing has to go on working in between: the calendar code of the core is being deleted now, on a branch of its own, and goes as soon as the storage of the app answers for the first time.
