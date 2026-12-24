# Calendar

The calendar of a.cloud in the browser: day, four days, week, month, year and agenda, several calendars, sharing, invitations, search, undo, import and export. In English and German. Events are kept in the calendars of the core, so phones and other programs see the same ones over CalDAV.

## What is where

| Folder | Content |
| --- | --- |
| `src/ical` | reading and writing events as iCalendar, repeating rules, time zones; knows nothing of the rest |
| `src/events` | creating, changing, answering, undoing and finding events |
| `src/calendars.rs`, `src/sharing.rs`, `src/people.rs`, `src/settings.rs` | calendars, who sees them, who is invited, what a person has set |
| `src/provider` | the only place that talks to the calendars of a.cloud, with types of its own |
| `src/api.rs`, `src/dates` | what other apps may ask, see below |
| `src/screens.rs` | every address the page and the grid ask |
| `page` | the frame of the page; passes questions of the grid on to the server part |
| `surface` | the grid, drawn in a `Surface`: `app/engine` works out what to show, `app/state` holds it, `app/views` draws it, `ui` holds the elements |
| `tests` | tests against a real PostgreSQL |

`surface/calendar.css` is made from `surface/styles` with `npm run styles`.

## For other apps

`acloud-plugin add --optional calendar` gives an app these functions, always with the rights of the person who asks:

| Function | Given | Answer |
| --- | --- | --- |
| `between` | name of the asking app, from, to in Unix seconds, up to 14 months | the dates in order, series as single dates, from own and shared calendars, a meeting in several calendars once; called-off ones are left out |
| `plan` | name of the asking app and `Planned` | nothing; the same `key` again changes the event and keeps its colour, reminders and answers |
| `cancel` | name of the asking app, key | whether there was one; the guests are told |
| `calendars` | | ids of the calendars the person sees |

- `key` is made of letters, digits and `-_.:`. In `between` it comes back for everybody who may read the event, also for guests, but only to the app that made it. An event with the UID `<key>@<app>` counts as made by that app, so meetings Chat planned before are found.
- `start` and `end` of `Planned` look like `2027-03-02T09:00:00`, in `time_zone`. `guests` are ids of people; the list replaces the one before.
- `start` and `end` of `Dated` are Unix seconds. A whole day goes from midnight to midnight in UTC, whatever the zone of the reader.
- `busy_only` marks events of which the person may only see the time: title, place, guests and key are empty.
- Only the organizer changes or cancels; anybody else gets "not allowed".
- `DATES_CHANGED` tells the id of a calendar in which something changed. A page watches the calendars from `calendars` and draws again.

## Work on it

```bash
npm ci
```

```bash
acloud-plugin dev
```

```bash
npm test && acloud-plugin check && acloud-plugin test && acloud-plugin build
```

[SCORECARD.md](SCORECARD.md) lists what works and what is missing. [CORE-REQUESTS.md](CORE-REQUESTS.md) lists what the platform would have to offer for the rest.

`src/ical/windows_zones.txt` holds the time zone names of Windows and their IANA names, as in the `windowsZones` data of Unicode CLDR.
