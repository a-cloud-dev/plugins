# What Calendar needs from the core

Each entry says what is missing, why, and what it could look like. Until an entry arrives, Calendar does without it; nothing here is built around the platform. Checked with SDK 25bc533 and the a.cloud of the round-2 branch, by reading the source unless a line says otherwise.

## First of all

| Missing | Why | Could look like |
| --- | --- | --- |
| An address for the people of the directory | `directory::find` gives `id` and `name`. An `ATTENDEE` needs `mailto:<address>` or `principal:principals/users/<user name>`, and the server finds the person only by one of the two. So a plugin cannot invite anybody by picking them. | `Party { .., address }`, or an `ATTENDEE` of `principal:principals/ids/<id>` that the server understands |
| Which address am I | To show "Going?" the page has to find its own person among the guests. `me()` has no address. | `Actor { .., addresses: Vec<String> }`, or `Object.my_answer: Option<Rsvp>` |
| Requests to other servers | Subscribing to a calendar link. `acloud::fetch` is behind `drafts`, and its hosts are fixed in `plugin.toml`, while a person types the address of their calendar. | `collections::subscribe(url, details, every)`: the core fetches, with its guard against internal addresses, and shares one copy among all subscribers |

## Page elements

The page draws its grid in a `Surface`, from the same code as the host's own grid. These elements would let it go back to the host.

| Missing | Why | Could look like |
| --- | --- | --- |
| Time grid | Week, day and month are the app. The host has them as `ui/ScheduleGrid`. | `Schedule` with the properties of `ScheduleGridProps`: `view, columns, items, busy, onCreate, onMove, onResize, onOpen` |
| Small month | Jumping to a date. | `MonthPicker value marked weekNumbers onChange` |
| Side bar entries that can be ticked | Every calendar needs its colour, a tick and a menu; `NavItem` is a link. | `NavItem checked onCheck colour actions` |
| Time of day | The host has `ui/kit/TimeField`. | `TimeField` |
| Message with a way back | "Event moved. Undo" is how a calendar forgives. `Toast` has no action. | `Toast action={{ label, onPress }}` |
| `Hotkey` for `mod+z`, `delete` and the arrows | Keys work in the surface only while it has the focus. | the same names as today |
| A surface as high as the room that is left | `height` takes pixels or the default `calc(100dvh - 12rem)`, so the page scrolls or leaves a gap. | `height="fill"` |

## Data

| Missing | Why | Could look like |
| --- | --- | --- |
| Which occurrence of a series | `Occurrence` has key, start and end. Changing "only this one" needs its recurrence id; the plugin expands the series a second time to know it. | `Occurrence.recurrence_id: Option<String>` |
| Working hours and time zone of others | Suggestions for a common time should respect them. | in `scheduling::free_busy` |
| Repeating events and time zones in the test stand-ins | `between` reads all times as UTC and shows a series once, so clock changes can only be tested in the plugin's own functions and on a real server. | the expansion of the server in the test kit |
| Page routes in several files | All routes must stand in one module. | `pub(crate)` for the generated route |

## Done or in work

| Entry | State |
| --- | --- |
| A surface could not be packaged: the manifest never named `acloud:surface`, the script was left out | being built in the SDK, branch `sdk/surface-package` |
