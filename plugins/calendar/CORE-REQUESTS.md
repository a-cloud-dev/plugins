# What Calendar needs from the core

Each entry says what is missing, why, and what it could look like. Until an entry arrives, Calendar does without it; nothing here is built around the platform. Checked with SDK ee75d9e and a.cloud 73fdd82f, by reading the source unless a line says otherwise.

Calendars and scheduling will leave the core and become a provider of their own. Calendar calls them only in `src/provider`, so nothing else has to change then; the entries under Data are for that provider, not for the platform.

## First of all

| Missing | Why | Could look like |
| --- | --- | --- |
| Requests to other servers | Subscribing to a calendar link. `acloud::fetch` is behind `drafts`, and its hosts are fixed in `plugin.toml`, while a person types the address of their calendar. | `collections::subscribe(url, details, every)`: the core fetches, with its guard against internal addresses, and shares one copy among all subscribers |

## Page elements

The page draws its grid in a `Surface`, from the same code as the host's own grid. These elements would let it go back to the host.

| Missing | Why | Could look like |
| --- | --- | --- |
| Time grid | Week, day and month are the app. The host has them as `ui/ScheduleGrid`. | `Schedule` with the properties of `ScheduleGridProps`: `view, columns, items, busy, onCreate, onMove, onResize, onOpen` |
| Small month in the side bar | Jumping to a date. Until then it opens from the title of the view. | `MonthPicker value marked weekNumbers onChange`, allowed as a child of `Page` beside `NavSection` |
| Side bar entries that can be ticked | Every calendar needs its colour, a tick and a menu; `NavItem` only is a link. Until then the calendars stay in a side bar of the page's own, and the page asks for `nav="none"`. | `NavItem checked onCheck actions onAction`, with `colour` beside the tick |
| Side bar entries that act, or keep the page | A `NavItem` of the page that is open draws it anew, so a `Surface` starts again and loses the week and what is written; seen in the browser. Every app with a surface or a filter in its side bar meets this. | `NavItem onPress pressed` instead of `to`, or links within one view visited with `preserveState` as `useVisit` does |
| A single `NavAction` without a menu | With `nav="none"` "New" opens a menu with one entry, one click more. | the shell runs the only action at once, with its own label |
| `Hotkey` for `mod+z`, `delete` and the arrows | Keys work in the surface only while it has the focus. | the same names as today |

## Notices

| Missing | Why | Could look like |
| --- | --- | --- |
| A notice of a plugin in the language of its reader | `text_of` in `crates/core/src/capabilities/notices.rs` always takes `en`; seen in a German account: "Soon: Dentist" between German notices. The German text is in `plugin.toml`. Every app with notices has this. | keep the kind and the arguments, choose the text when the feed is read |
| `/` inside a surface leads into the search | The guide says `/` leads into the field, but a surface passes on only `mod` keys. In the calendar the keyboard is nearly always in the surface, so `/` does nothing there and only `Ctrl` `K` works. | pass on `/` like the `mod` keys while nobody types, or `surface.search()` |
| A new notice shows itself on an open page | A reminder only puts a dot on the bell, up to a minute late, and up to ten minutes late in a tab in the background. Every app has this gap. | `features/shell/Overlays.tsx` already asks for `notifications` every minute. It remembers the ids it has seen, takes the first answer as known, and calls `notify` of `ui/hooks/snackbar.ts` with the text, "Open" and the id of the notice for each new unread one. Apps a person has silenced are not in the answer. `showNotification` of `ui/hooks/browserNotifications.ts` exists and is used nowhere: it can do the same for a tab in the background, once the person has allowed it, if the poll keeps running there |

## Between apps

| Missing | Why | Could look like |
| --- | --- | --- |
| Which app calls | A key of `plan` belongs to the app that calls, but a function of `#[acloud::export]` cannot learn who that is, so each app says its own name. An app that gave a false name could change the meetings of another one. Every app that keeps things for others has this. | `acloud::caller()` with the name of the plugin; the first argument of three functions then goes away |
| A struct called `Guest` in an export | `cargo test` passes, the build for the server fails with "expected a type, found a trait": the name is taken by the generated code. | refuse it by name, as `Failure` is |
| An event about a person | `Event` is about a table of the plugin. `DATES_CHANGED` tells the calendar, so an app has to watch each calendar instead of the person. | with the storage in this app: publish it for everybody who sees the calendar |
| The test kit with free and busy | On the server a calendar shared as free and busy shows its events as "Busy" with `masked`; the stand-in shows none. | the same in the stand-in |

## Invitations, answers, reminders and shared calendars through the general parts

What Calendar needs once the core no longer does it. Read in SDK ee75d9e.

| Part | There today | Missing |
| --- | --- | --- |
| Invitations | People of this a.cloud: a copy in the calendar of the guest can be written by the storage itself, with a notice. `mail::Draft` sends text and attachments. | Mail to guests from outside is built (`src/invitations.rs`) with an attachment `text/calendar; method=REQUEST`. Missing: a part of that kind beside the text (`multipart/alternative`), which is what other programs surely show with Yes and No; and the mail address of a person (`directory::Party` has none) |
| Answers | People of this a.cloud: the storage writes the answer to the event of the organizer. | Answers by mail are read while the calendar is open (`src/answers.rs`). In the background nothing may read them, so an answer waits until the organizer opens the calendar |
| Who is reached | The storage marks a guest it has told itself with `SCHEDULE-STATUS=1.2`; all other guests with a mail address get an email. | the new storage has to keep that mark; a change made on a phone sends no email, because no person's request of this app is behind it |
| Reminders | `jobs` at a time and with a key that replaces the older run; a notice to one person | the notice in the language of its reader and on an open page within seconds, both announced; for a series only the next reminder should wait, the job then sets the one after it |
| Shared calendars | `sharing::Resource` with people, groups and everyone, `accessible`, `who_may` | "busy" as a right that shows only times is an action like any other, nothing is missing; `who_may` needs the caller to have a right, so a job cannot ask who sees a calendar |

## Data

| Missing | Why | Could look like |
| --- | --- | --- |
| Which occurrence of a series | `Occurrence` has key, start and end. Changing "only this one" needs its recurrence id; the plugin expands the series a second time to know it. | `Occurrence.recurrence_id: Option<String>` |
| Working hours and time zone of others | Suggestions for a common time should respect them. | in `scheduling::free_busy` |
| Repeating events and time zones in the test stand-ins | `between` reads all times as UTC and shows a series once, so clock changes can only be tested in the plugin's own functions and on a real server. | the expansion of the server in the test kit |
| Search in all of an event | `collections::entries` looks at titles only, so a place or a guest finds nothing. | `Filter { text, within: Title \| Everything }` |
| A note with an answer, and another time | "Yes, but ten minutes late" reaches an organizer by mail; one of the same a.cloud not, because `scheduling::respond` takes only the answer. "How about Thursday?" reaches nobody. For the new storage: the note stands as `X-RESPONSE-COMMENT` at the `ATTENDEE`. | `respond(key, reply, note)` and `propose(key, start, end, note)`, which the organizer accepts with one click |
| The mail address of a guest | "Email guests" cannot write to anybody of the same a.cloud: `scheduling::addresses` gives `principal:principals/users/ben`, and `directory::Party` has no address. | An optional `email` in `directory::Party`, for people who show theirs, or a way to open a new mail to these people by their ids |
| Birthdays | Another app may not read the birthdays of the address book as a calendar. | a calendar `birthdays` the core fills, like the holidays of a region |

## Done or in work

| Entry | State |
| --- | --- |
| Many events at once | a.cloud round 4 |
| The bundle of a page compressed | a.cloud f8849ccf: 50 KB with brotli instead of 153 KB |
| A button in the head of a section | `NavSection action`; used once the calendars can move into the side bar |
| Import without invitations, links out of a surface, a surface as high as the room, the right dark theme, `TimeField`, `Toast action` | SDK d71ddcb and a.cloud 9628b4f1; the first four are used |
| Reminders reach everybody who sees the calendar | a.cloud 6496f3cd |
| A surface could not be packaged | SDK, `sdk/surface-package` |
| Addresses for organizer and guests, and which of them is me | `scheduling::addresses` and `my_addresses`, SDK `sdk/addresses`, core `platform2/scheduling-addresses` |
| A plugin with `#[acloud::on_alarm]` could not be built | SDK `sdk/addresses` |

## Things

| Kind | Its card | Slots of its pages |
| --- | --- | --- |
| Event | Title, day and time in the reader's zone, place, calendar colour, own answer with Yes, Maybe, No | `event.body` about the event, below the description in its card and in the editor, full width, up to 240 pixels: files, notes, a call. `event.actions`, in the menu of the event |
| Calendar | Name, colour, owner, next three events | `calendar.actions`, in the menu of the calendar |

Buttons Calendar wants to put on things of others:

- On a person: free times, new event with this person.
- On a mail, an issue, a page or a message: new event about it, with its title and a link back.
- On an event it asks others for: write to all guests, start or join a call.
