# What Calendar needs from the core

Each entry says what is missing, why, and what it could look like. Until an entry arrives, Calendar does without it; nothing here is built around the platform. Checked with SDK 9e4384e and a.cloud 52ea6e80, by reading the source unless a line says otherwise.

Calendars and scheduling live in this app since they left the core. What the storage still needs from the platform stands at the end of [MOVE.md](MOVE.md).

## First of all

| Missing | Why | Could look like |
| --- | --- | --- |
| Requests to other servers | Subscribing to a calendar link. `acloud::fetch` is behind `drafts`, and its hosts are fixed in `plugin.toml`, while a person types the address of their calendar. | `collections::subscribe(url, details, every)`: the core fetches, with its guard against internal addresses, and shares one copy among all subscribers |

## Page elements

The page draws its grid in a `Surface`, from the same code as the host's own grid. These elements would let it go back to the host.

| Missing | Why | Could look like |
| --- | --- | --- |
| Time grid | Week, day and month are the app. The host has them as `ui/ScheduleGrid`. | `Schedule` with the properties of `ScheduleGridProps`: `view, columns, items, busy, onCreate, onMove, onResize, onOpen` |
| Small month in the side bar | Jumping to a date. Until then it stands in the side bar the page draws itself. | `MonthPicker value marked weekNumbers onChange`, allowed as a child of `Page` beside `NavSection` |
| Side bar entries that can be ticked | Every calendar needs its colour, a tick and a menu; `NavItem` only is a link. Until then the calendars stay in a side bar of the page's own, and the page asks for `nav="none"`. | `NavItem checked onCheck actions onAction`, with `colour` beside the tick |
| Side bar entries that act, or keep the page | A `NavItem` of the page that is open draws it anew, so a `Surface` starts again and loses the week and what is written; seen in the browser. Every app with a surface or a filter in its side bar meets this. The gear of `settings` is such a link too: it loads the grid again, about 0.7 s, and Undo forgets what was done. The days in view are carried over since 0.91.0 with `useShared`. | `NavItem onPress pressed` instead of `to`, or links within one view visited with `preserveState` as `useVisit` does |
| A phone keeps 80 px free below a `Surface` once the page has an `AppHeader` | `shell.tsx` leaves the room for the round button out only when `sole` is a `Surface`, and `sole` is only looked for without a header. So the grid ends 80 px too early on every phone; seen in the browser at 375 px. | `sole` looked for with a header as well |
| Buttons on the left of the bar | Google Calendar has Today, the arrows and the month together on the left. With `AppHeader` all buttons stand to the right of the search, and before a `Spacer` they make a second row. | in a filled page, what stands before a `Spacer` goes between the name of the app and the title, as `start` of a `FileBar` does |
| The menu button for a side bar the page draws | With `nav="none"` it opens a drawer over the page. Our calendars stand in a column of the grid, so the bar needs a second button "My calendars". | `Page onMenu`: the page folds its own column, or the ticked entries above, then the column can go |
| The drawer closes when its open entry is pressed again | It closes when the address changes, so pressing the entry of the address one is at leaves it open. | the drawer closes with every press on an entry |
| `Hotkey` for `mod+z`, `delete` and the arrows | Letters now also work while the bar has the focus, these do not. | the same names as today |

## Notices

| Missing | Why | Could look like |
| --- | --- | --- |
| `/` inside a surface leads into the search | The guide says `/` leads into the field, but a surface passes on only `mod` keys. In the calendar the keyboard is nearly always in the surface, so `/` does nothing there and only `Ctrl` `K` works. | pass on `/` like the `mod` keys while nobody types, or `surface.search()` |
| A notice the open page shows by itself | Since a.cloud 69ade351 a notice comes as a card on the open page. The calendar has a card of its own for a reminder, on the minute and with "in 5 minutes", so a person sees the same reminder twice: seen in the browser. The card also covers "New" and the bell. Chat and Mail, which show new messages themselves, meet the same. | the page says which kinds it shows itself, such as `<Page ownNotices={['reminder']}>`, or a notice carries up to two actions of its app, then the calendar drops its card |
| Notices by mail | The SDK says a notice goes out "in the bell and by mail as they have set it". On the pair 0.91.0 the page Notifications of the account has one switch for each app and nothing about mail, and no mail was seen. The calendar chooses for each calendar what one hears of; the way it takes is the same for every app. | A choice of bell or mail for each app, for all apps alike |

## Between apps

| Missing | Why | Could look like |
| --- | --- | --- |
| Which app calls | A key of `plan` belongs to the app that calls, but a function of `#[acloud::export]` cannot learn who that is, so each app says its own name. An app that gave a false name could change the meetings of another one. Every app that keeps things for others has this. | `acloud::caller()` with the name of the plugin; the first argument of three functions then goes away |
| A struct called `Guest` in an export | `cargo test` passes, the build for the server fails with "expected a type, found a trait": the name is taken by the generated code. | refuse it by name, as `Failure` is |
| An event about a person | `Event` is about a table of the plugin. `DATES_CHANGED` tells the calendar, so an app has to watch each calendar instead of the person. | with the storage in this app: publish it for everybody who sees the calendar |

## Invitations, answers, reminders and shared calendars through the general parts

The storage is part of the app now, so what stood here about it is ours to do. Read in SDK 4413667.

| Part | There today | Missing |
| --- | --- | --- |
| Invitations | People of this a.cloud: a copy in the calendar of the guest can be written by the storage itself, with a notice. `mail::Draft` sends text and attachments. | Mail to guests from outside is built (`src/invitations.rs`) with an attachment `text/calendar; method=REQUEST`. Missing: a part of that kind beside the text (`multipart/alternative`), which is what other programs surely show with Yes and No; and the mail address of a person (`directory::Party` has none) |
| Shared calendars | `sharing::Resource` with people, groups and everyone, `accessible`, `who_may` | "busy" as a right that shows only times is an action like any other, nothing is missing; `who_may` needs the caller to have a right, so a job cannot ask who sees a calendar |

## Data

| Missing | Why | Could look like |
| --- | --- | --- |
| Who is in a group | Inviting "Sales" as Google does: `directory::find` gives groups, nothing gives their people, so nobody could be invited or told, and nobody's free times be shown. | `directory::members(group, limit) -> Vec<Party>`, only for groups the asking person may see |
| The mail address of a guest | "Email guests" cannot write to anybody of the same a.cloud: an event names them `principal:principals/users/ben`, and `directory::Party` has no address. | An optional `email` in `directory::Party`, for people who show theirs, or a way to open a new mail to these people by their ids |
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
