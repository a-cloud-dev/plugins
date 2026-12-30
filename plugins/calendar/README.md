# Calendar

The calendar of a.cloud in the browser: day, four days, week, month, year and agenda, several calendars, sharing, invitations, search, undo, import and export. In English and German. Events are kept in tables of its own, and the app answers CalDAV itself, so phones and other programs see the same ones. [MOVE.md](MOVE.md) lists the proofs.

## What is where

| Folder | Content |
| --- | --- |
| `src/ical` | reading and writing events as iCalendar, repeating rules, time zones; knows nothing of the rest |
| `src/events` | creating, changing, answering, undoing and finding events |
| `src/calendars.rs`, `src/sharing.rs`, `src/people.rs`, `src/settings.rs` | calendars, who sees them, who is invited, what a person has set |
| `src/invitations.rs`, `src/answers.rs` | emails to guests from outside, and what they answer |
| `src/ahead.rs` | the day of a person for the start page |
| `src/writing.rs` | a message to all guests of an event |
| `src/proof.rs`, `src/guests.rs` | the secret of each invitation; whom a person has invited by email before |
| `src/find.rs` | events and tasks in the search of the cloud; `src/store/searching.rs` keeps who may find them and how far each calendar is taken in |
| `src/tasks.rs` | tasks: `VTODO` in the calendars; a list is a calendar that takes only tasks, a star is `PRIORITY`, the order by hand `X-APPLE-SORT-ORDER`, a subtask `RELATED-TO`; `src/ical/task.rs` reads and writes one |
| `src/files.rs` | files on an event: linked as `/f/<id>` from Files, uploaded into a folder of the person there; `src/store/attached.rs` keeps the copies made before |
| `src/importing.rs`, `src/transfer.rs` | importing a file in parts, named by their place in it; exporting in steps |
| `src/feeds` | calendars subscribed by their address, and holidays; `src/store/fed.rs` keeps them |
| `src/words.rs` | the words of these emails in both languages |
| `src/provider` | what the page and other apps ask of the calendars, with types of its own |
| `src/store` | the tables: calendars, events, changes, rights, reminders that are due |
| `src/dav` | CalDAV under `/remote.php/dav/calendars` |
| `src/schedule` | invitations and answers between people of this a.cloud, free and busy times |
| `src/upkeep.rs`, `src/work.rs` | reminders, old changes, what goes when a person goes |
| `src/api.rs`, `src/dates` | what other apps may ask, see below |
| `src/screens.rs` | every address the page and the grid ask |
| `page` | the page, drawn with the elements of `@a-cloud/ui`: `page/suite` |
| `page/logic` | what the page works with and draws nothing: `engine` works out what to show, `state` holds it, `data` asks the server, `nlp` reads sentences |
| `tests` | tests against a real PostgreSQL |

## For other apps

`acloud-plugin add --optional calendar` gives an app these functions, always with the rights of the person who asks:

| Function | Given | Answer |
| --- | --- | --- |
| `between` | id of the asking app, from, to in Unix seconds, up to 14 months | the dates in order, series as single dates, from own and shared calendars, a meeting in several calendars once; called-off ones are left out |
| `plan` | id of the asking app and `Planned` | nothing; the same `key` again changes the event and keeps its colour, reminders and answers |
| `meeting` | id of the asking app, key | `Standing`: the meeting as it stands `now`, or nothing |
| `change` | id of the asking app, key and `Changes` | whether there was one; only what is sent changes, the rest stays |
| `cancel` | id of the asking app, key | whether there was one; the guests are told |
| `calendars` | | ids of the calendars the person sees |
| `busy` | up to 50 ids of people, from, to in Unix seconds, up to 14 months | `BusyTimes` for each of them in the same order: `is_visible`, and when they are `taken`, without what for. Only who shares a calendar with the person is visible |
| `answer` | the text of an invitation, who sent it, the answer | enters it like `respond_to`, but sends nothing: gives the finished letter (`from`, `to`, `subject`, `text`, `calendar`) for a mail app to send itself, or nothing when the organizer has been told directly |
| `reached_at` | up to 50 mail addresses | nothing; from now on these addresses count as the person's own in invitations, beside the confirmed one: whoever is invited under one of them gets the event directly, without email. An address that two people give counts for neither. A new list replaces the old one. For a mail app that gives people addresses: call it when they change |
| `invitation` | the text of an `.ics` from a mail | `Invited`, or nothing when it is no invitation; enters nothing |
| `arrived` | the text of an `.ics` from a mail, the address in From of that mail | whether it changed anything: an answer of a guest, another time a guest proposes, or a change or cancelling of an event the person has answered. To be called for every mail that arrives with one, again does no harm. Everything else changes nothing |
| `respond_to` | the same text as for `invitation`, the address in From of that mail and `Reply` | nothing; the event stands in the calendar and the organizer gets a mail. Later changes from that address count when they carry the secret of this invitation |
| `respond` | the same without From | the same, but later changes count only from the address of the organizer |

- The id of the asking app must be its own: a.cloud says who calls, and any other name is refused.
- `key` is made of letters, digits and `-_.:`. In `between` it comes back for everybody who may read the event, also for guests, but only to the app that made it. An event with the UID `<key>@<app>` counts as made by that app, so meetings Chat planned before are found.
- `start` and `end` of `Planned` look like `2027-03-02T09:00:00`, in `time_zone`. `guests` are ids of people; the list replaces the one before.
- `start` and `end` of `Dated` are Unix seconds. A whole day goes from midnight to midnight in UTC, whatever the zone of the reader.
- `busy_only` marks events of which the person may only see the time: title, place, guests and key are empty.
- Somebody may have changed a planned meeting in the calendar since. `Standing` says what `Planned` cannot: `own_rhythm` for a repetition like every second week or one with an end (`repeat` is then `Never`), `whole_day`, and `others`, guests without an id, such as those by mail. To change a meeting, send `change` only the fields a person has touched. `plan` sets everything anew and would undo such a repetition.
- A whole day stays one when `when` goes from midnight to midnight. `guests` replaces the people with an id; `others` stay.
- Only the organizer reads, changes or cancels it with a key; anybody else gets "not allowed".
- `invitation` takes up to 128 KiB with one event, asked for or called off by somebody with a mail address. `organizer` and `address` are what the file claims, so show the sender of the mail beside them. `answer` is what the person said for this time, `outdated` that a newer version stands in the calendar, `is_guest` whether they are invited at all; without that, offer no answer.
- `respond` refuses an invitation that is out of date, called off, not for this person, or for an event somebody else organizes. The mail leaves after 30 seconds, only to the organizer. Without an address to send from nothing is entered.
- `DATES_CHANGED` tells the id of a calendar in which something changed. A page watches the calendars from `calendars` and draws again.

## What it asks of other apps

Guests are suggested from Contacts with `find` where that app is installed, and from the directory and earlier invitations without it.

Where Contacts is installed, the birthdays of a person's own contacts are a calendar of their own under "Other calendars": read only, shown or hidden like any other, asked from `contacts.birthdays` at every load, so a changed contact shows with the next one. An age is told only where the year of birth is known. CalDAV and the export do not carry it.

## When a person is gone

The calendars of a person who is gone for good go to the person the administrator chose, under a name of their own where one is taken, private events too, as with a mailbox; a notification says so. With nobody chosen, a calendar that is shared stays with those who have it, its private events stay hidden from them and out of the search, and it is never removed on the app's own: whoever alone may share it and was not appointed by the gone owner becomes its owner, and one nobody holds stays until the server says it is deleted (the event `thing.deleted` of a.cloud 0.8.4); one that nobody else has is removed at once. The `orphan` table only remembers that such a calendar is one, whom it was shared with and whom the owner had appointed; rights are never read from it. Events keep the organizer they had: whoever takes a calendar over does not send its invitations in their own name, and guests hear nothing of a change or a cancellation.

## Begun from another app

Another app can begin an event or a task here (`[[begins]]` in `plugin.toml`, forms in `page/begin`, needs kit 139). The form opens filled and nothing is stored before the person saves. A time that was not given is marked as a proposal for an event and left empty for a task. Files are linked, not copied, and the event or task keeps a way back to where it came from. From a meeting, its menu offers a mail and a message to all guests.

## Rights of guests

`X-ACLOUD-GUESTS` in an event holds what guests may not do: `NO-INVITES`, `NO-LIST`. Without it they may invite others here (`POST /events/forward`) and see each other. With `NO-LIST` the copy of a guest and the mail to one name only the organizer and that guest.

## Guests from outside

A guest with a mail address gets an email with an `invite.ics` in the name of the organizer: when invited, when the time, place, title or text changes, and when it is called off or they are taken off the list. Reminders, colours and other guests are no reason to write. Whoever is invited to one date of a series hears only of that date. The email is written in the language of whoever sends it, English or German. It waits 30 seconds, and Undo calls it back in that time.

Answers go to the confirmed address of the organizer. The calendar reads no mail: the mail app hands it what arrives, with `arrived`. Without that app the file of an answer is imported like any other file and then enters the answer. A note with an answer goes along as `COMMENT` and stands beside the guest; other guests do not get it. An answer to one date of a series counts for that date. An answer counts only when it comes from the address of the guest or carries the secret of their invitation, and only for the time it was given for. A person can send 100 mails an hour, and every guest gets one of their own.

An invitation from outside never comes into the calendar by itself. Once a person has answered it, later mails of the same organizer change it or call it off; what the person has set, such as reminders and colour, stays. The address of a sender can be forged, so such a mail can only touch an event of that organizer the person has answered, and never one they organize themselves.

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

`src/ical/windows_zones.txt` holds the time zone names of Windows and their IANA names, as in the `windowsZones` data of Unicode CLDR.

A file on an event is written as Nextcloud writes it (`nextcloud/calendar`, `src/components/Editor/Attachments/AttachmentsList.vue` and `src/store/calendarObjectInstance.js`, `main` on 2026-12-30): `ATTACH` with `/f/<id>`, `FILENAME` and `X-NC-FILE-ID`. Nextcloud puts the path into `FILENAME`; here it is the name, as the calendar does not know the path. a.cloud answers no `/f/<id>` yet, so other programs cannot follow the link.
