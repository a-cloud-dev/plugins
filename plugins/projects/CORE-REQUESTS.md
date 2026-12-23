# What Projects needs from the core

Each entry says what is missing, why, and what it could look like. Until an entry arrives, Projects does without it; nothing here is built around the platform. Checked with SDK 1dc74ef and a.cloud 6496f3cd.

## First of all

| Missing | Why | Could look like |
| --- | --- | --- |
| **Fault:** the test kit lets everybody read the shares | On the server `Resource::shares` needs the right `share` (`authorization/mod.rs`), in the test kit it needs nothing. A page that called it was green in 125 tests and refused every member who is no administrator. | `testing/sharing.rs` asks for `share` as the server does |
| Who holds a right on a thing | An assignee field needs the people of a project, and members may not read the shares. Projects now keeps a list of the people whom an administrator added, and asks `who_may` about them and about those who have or reported an issue. Members of a group are missing until they get their first issue, unless they are among the first 20 of the directory. | `resource.people(action, text, limit)` for everybody who may `view` it |

## Page elements

| Missing | Why | Could look like |
| --- | --- | --- |
| A ring in `Chart` | The share of every status, as Jira shows it; asked for in review 7. The kinds are line, bar, area and points. | `kind: 'ring'` with one series, `press` per part |
| **Fault:** `mod+enter` in `RichText` puts a page break into the text before it saves | Seen on 6496f3cd: a comment sent with the keys has a dashed line and an empty space below it, `data-page-break` is stored. The button "Save" is fine. | the save key wins over the page break in a field |
| Buttons in the head of a `SidePanel`, a path instead of a name | "Open on its own page" and "copy link" belong beside the key; now they stand beside the title. | `actions` as in `Section`, `path: [{ label, to }]` |
| An `IconButton` that copies an address | Only a `Menu` entry has `copy`. | `copy` on `IconButton` |
| A chip with a coloured ground | The kind of a status is seen at once in Jira; here it is a dot of 8 px. | `StatusChip tinted` |
| **Fault in the guide:** `onQuickAdd` | `guide/pages.md` names the property of `Board` so, the element listens to `onQuickadd`; the wrong name is not reported. | one name |
| An empty `RichText` that looks like a field | Without a value it is a line of grey text, for the description and for a comment (review round 4). `List` around it is refused by the strict check. | an edge and the background of a field while it is empty |
| `SidePanel` over the page between 768 and about 1100 px | At 768 px an open issue leaves about 90 px for the list, all titles disappear. | cover the page as on a phone until the page keeps 560 px |
| `Timeline`: a pale bar, dragging in an empty line, a text on a link | Dates that come from the sprint look like real ones, issues without dates cannot get them on the plan, and a red line does not say what is wrong. | `soft` on a row, `onSpan(row, start, end)`, `title` and `tone` on a link |
| `Chart`: a line in steps, a mark for today | Points left in a sprint fall at once, not slowly. | `curve: 'step'`, `marks: [{ at, label }]` |
| A page that fills the screen, `Chart` with a height | A wallboard on a television keeps the empty side bar and the search on top, and charts stay as low as on a desk. | `Page bare`, `Chart height: 'fill'` |
| `Tag` that gets shorter in a narrow `Property` | The long name of a goal ran out of the side column; it is a list row now. | truncate with the full text on hover |
| Marks at the bottom right of a card | Points and age belong there; now they stand beside the person at the top. | `end` beside `marks` |
| Columns in a `List` | Epic, status and points should stand below each other, and titles should start at one place. Projects fills labels with spaces, measured for Inter (`page/columns.ts`); it goes when lists can do it. A `Table` has columns but no dragging and no entry line. | `List columns={[{ key, width }]}` for the marks of its rows |
| A `Section` that folds | "Details" of an issue opens and closes with an action at the right of its heading. | `folded`, `onFold`, arrow before the title |
| New values in a `MultiSelectField` | A new label needs its own field. | `onCreate(text)` |
| "From Projects" on every page | Says nothing to a person who just chose Projects. | only where content comes from another plugin |
| Longer messages between page and host | A backlog stops at about 1,800 rows with "message too large"; Projects shows at most 1,500. | parts, or 4 MiB |
| One word mark that gets shorter, not drawn over the next one | In a narrow `Table` cell several `text` marks overlap, seen at 375 px. Key and summary are one text now. | `text` marks truncate, the last one takes the room |
| Same start for all values in `Property` | `Avatar` starts 8 px before a `Select`, a `TextField` 3 px after it. | in the host |
| `placeholder` of a `TextField` with `onChange` | It is in the contract but only drawn for fields with `onCommit`. | in the host |
| Fields in the cells of a `Table` | A time sheet is filled by typing into the cell of a day. Now a row opens a line of fields above the table. | `cell: { edit: true, text }` and `onEdit({ row, column, text })` |
| A face that can be pressed | People above a board are shown as their pictures, pressed to filter. `ToggleChip` has only words. | `ToggleChip mark={{ kind: 'avatar', … }}` |
| Is this a narrow screen? | Details are open on a wide screen and closed on a phone. The page runs in a worker without `screen`, so it asks `navigator.userAgent` for a phone; a narrow window is not noticed. | `useNarrow()` |
| `Calendar`: a month and a week | The month is a `Table` with a row per line of bars. Bars are arrows from cell to cell, nothing can be dragged, no day can be pressed to create, and at 768 px Saturday and Sunday need scrolling. The week is a `Board` with seven columns of 256 px, of which about five fit in 1440 px. | `Calendar view days entries={[{ id, title, from, until, signal, to }]} onMove onSpan onAdd` |
| **Fault:** an empty column of a `Board` takes a card only in its top 64 px | The grey column is as tall as its neighbours, but the part that listens for the drop has `min-h-16` (`resources/js/ui/BoardColumn.tsx`). A card dropped in the middle of an empty column falls back without a word. Seen on the board and in the week of the calendar, a.cloud 49d1ecae. | the listening part fills the column |
| Columns that give way by room, not by window | `hideOnNarrow` works below 768 px only and every column has the same fixed width. At 768 px seven columns stay and the growing one, the summary, is cut to about 15 letters; the same happens in a table inside a half-wide section. | `hideOnNarrow` by the width of the table, a least width for the `grow` column, `width: 'small' \| 'normal'` per column |
| An empty `MultiSelectField` in a form | In a dialog it is 32 px wide while nothing is chosen, the other fields fill the line. In a section it fills the line too. | same width as `Select` |
| Focus for a `RichText` from the page | Key `m` to comment, as in the yardstick. | `autoFocus` or `open` |
| Sign that a tab bar goes on, on a phone | The tabs are cut without a hint. | in the host |
| Pages somebody opens without an account | A form for customers and a booking page need them; the SDK has `visitor()` and `is_anonymous`, but the server of our pair always hands over none (`page_wire.rs`). Forms work for everybody signed in until then. | a route marked as open, with a limit of calls per address |
| Hover text on a `ToggleChip` | Who gave a reaction; asked for in the review of bf202ba. Until then the names stand in the menu "React". | `hint` on `ToggleChip` |
| `RichText` in the letter of the page | The text of a comment runs in another letter than everything around it; the element draws it, the plugin cannot set it. | the letter of the page in fields and in read-only text |

## Data and server

| Missing | Why | Could look like |
| --- | --- | --- |
| Taking back what was told about one issue | A notice or an entry of the search is about the project, since an issue is no resource. When an issue is hidden or deleted, its notices stay. | a `topic` beside `about`, and `withdraw(topic)` |
| One question for all rights on a resource | "May I read, write, manage" are three calls; each host call costs about three statements. | `resource.my_actions()`, kept for the request |
| Cheaper host calls | A page with 25 calls spends about half of its time on the platform's own statements. | keep caller, grants and plugin for one request |
| Savepoints | A bulk change stops at the first refused statement. | `acloud::db::savepoint(|| …)` |
| Limits of one call | An import of 2,500 rows ends in "budget exhausted: calls to the platform", 500 rows already in "too much at once", though the test kit lets both pass. Ours goes in pieces of 200 now. Wanted: the limits written down in the guide, the same limits in the test kit, `publish_all` for events. |
| Tools for the assistant | "Create an issue", "my open issues" from chat. | `#[acloud::tool]` |
| Mail in | Issues from mail. | event `mail.received` with an address per project |

## What for: the general pieces of 16:45

| Piece | What Projects does with it |
| --- | --- |
| Messages from outside | A forge reports a push, a branch, a pull request or a build. The plugin finds keys such as HARB-12 in it and shows them on the issue; a rule can start from it. One address per project with its own secret, which an administrator of the project makes, renews and removes. Needed of a message: the body up to 1 MiB, the headers, the id of the delivery against doubles. |
| Servers an administrator enters | The action "send a web request" of a rule: method, path, headers and a body with values of the issue, to one of the entered servers, chosen by name. Needed: the list of names for the menu, the secret put in by the server and never seen by the plugin, status and first 4 KiB of the answer for the log of the rule, a time limit of 10 s. |
| Both | Work in a job, with repeats when the other side does not answer, and a stop after many failures in a row. |

## Tools

| Seen | Effect |
| --- | --- |
| `[fetch] hosts` is fixed in `plugin.toml` | A rule that calls a server needs one the plugin cannot know. Wanted: the plugin declares that it asks for servers, the administrator adds and removes them, the plugin reads the list. |
| `Image` is as wide as its column | Files on an issue as small tiles need a height or a size, as in a strip of pictures. |
| `#[event]` asks for a `///` sentence, `xtask verify --rules plugin` forbids every comment | A plugin with an event can never be green. `comments` could let the line above `#[event]` pass, or the sentence becomes `#[event("…")]`. |
| Installing takes over 30 s while the machine is busy | `acloud-plugin dev` says "Server Error" although the install would finish. |
| First view right after an install under load | "This app page stopped". It has not come back with the release server. |
| The test kit has one organisation and one connection | Two people who change the same rank at the same time cannot be tested. |

## Things

What Projects has, what others could show of it, and what it would take from them. Nothing of this is built yet.

| Kind | What it is | Card, small | Card, large | Whoever may not see it |
| --- | --- | --- | --- | --- |
| `issue` | an issue, by its key such as HARB-12; old keys after a move lead to it | sign of the type, key, summary, struck when done, status | also assignee, priority, due date (red when late), project, progress of its subtasks | "No access" |
| `project` | a project, by its key | colour, name, key | also lead, open and finished issues, running sprint with days left | "No access" |
| `sprint` | a sprint of a project | name, state, days left | also goal, finished of all points | "No access" |
| `release` | a version of a project | name, date, finished of all | also driver, approvals | "No access" |
| `goal` | a goal of the organisation | name, state | also owner, progress | "No access" |

A security level can hide a single issue from people who see its project, so a card is always asked for by the reader, never kept for all.

Buttons on things of others:

| On | Button | What it does |
| --- | --- | --- |
| mail, chat message, page, event, file | Create issue | opens the short dialog with the title filled in and a link back to the thing |
| mail, chat message, page, event, file | Link to issue | searches an issue and links both ways |
| person | Open issues | the issues assigned to the person, only those the reader may see |

Slots of Projects, which other apps can fill:

| Slot | About | Where | How large |
| --- | --- | --- | --- |
| `issue.panel` | one issue | in the column of details, below the fields | column width 280 to 400 px, up to 300 px high, folded when empty |
| `issue.activity` | one issue | a tab beside comments, history and work log | width of the text, any height |
| `issue.links` | one issue | rows among the linked things | one line each |
| `project.page` | one project | a tab of the project | the whole page |
| `project.summary` | one project | a section on the summary | half the page, up to 400 px high |
| `dashboard.gadget` | the reader | a tile of a dashboard | a third to the whole width, 200 to 400 px high |

What Projects would put into slots of others: the open issues of a project beside a page of the wiki, the issues due on a day in the calendar, the issues of a channel beside a chat.
