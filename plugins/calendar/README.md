# Calendar

The calendar of a.cloud in the browser: day, four days, week, month, year and agenda, several calendars, sharing, invitations, search, undo, import and export. In English and German. Events are kept in the calendars of the core, so phones and other programs see the same ones over CalDAV.

## What is where

| Folder | Content |
| --- | --- |
| `src/ical` | reading and writing events as iCalendar, repeating rules, time zones; knows nothing of the rest |
| `src/events` | creating, changing, answering, undoing and finding events |
| `src/calendars.rs`, `src/sharing.rs`, `src/people.rs`, `src/settings.rs` | calendars, who sees them, who is invited, what a person has set |
| `src/provider` | the only place that talks to the calendars of a.cloud, with types of its own |
| `src/screens.rs` | every address the page and the grid ask |
| `page` | the frame of the page; passes questions of the grid on to the server part |
| `surface` | the grid, drawn in a `Surface`: `app/engine` works out what to show, `app/state` holds it, `app/views` draws it, `ui` holds the elements |
| `tests` | tests against a real PostgreSQL |

`surface/calendar.css` is made from `surface/styles` with `npm run styles`.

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
