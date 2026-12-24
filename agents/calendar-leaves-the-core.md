# The calendar leaves the core

Your app becomes the only owner of calendars: its own tables, its own sync for phones and computers, no line about events left in a.cloud. The owner of a.cloud wants this most of all.

## Who does what

| You (`app/calendar`) | Lead (`lead/calendar-storage`) |
| --- | --- |
| Put every access to events and calendars of the core into **one** module, `src/shelf/`, behind plain functions (read a range, one event, write, delete, move, share, answer, free times). Pages, search, export and jobs call only this module. | Tables for calendars, events, shares and changes, and the functions of that module on top of them. |
| Tests for that module that say what it does for a person, not how the core does it, so that they stay when the inside is exchanged. | CalDAV: answers the paths below with `#[acloud::serve]`. |
| Invitations by mail, answers, reminders and shared calendars through the general parts (mail, notices, jobs, people), listed with what is missing in `CORE-REQUESTS.md`. | Moving the invented test data, speed, removing the core code. |

Start with the first line now, it needs nothing new. Write no CalDAV and no tables. Tell in `STATUS.md` when the module stands and which functions it has; the lead then exchanges the inside.

## What the app answers in the end

- Paths: `/.well-known/caldav` leads to `/remote.php/dav/`; `/remote.php/dav/calendars/{user}/`, `{calendar}/`, `{calendar}/{object}.ics`, `inbox/`, `outbox/`. A shared calendar is `{uri}_shared_by_{owner}`. The calendar `personal` exists on first use and cannot be deleted.
- Limits: 100 calendars, 1 MiB for an event, 50,000 events in a calendar.
- Methods: PROPFIND, PROPPATCH (name, description, colour, time zone), MKCALENDAR, MKCOL, GET, HEAD, PUT with `If-Match` and `If-None-Match`, DELETE, COPY and MOVE between own calendars, POST to the outbox for free times.
- Reports: calendar-query, calendar-multiget, sync-collection.
- Proven today by `crates/dav/tests/dav/caldav*.rs` and `crates/core/tests/it/{collections*,calendar_*}.rs` in a.cloud. The same proofs have to hold for the app before the core code goes.

Until the core code is gone an app cannot claim these paths; nothing changes for people before that.
