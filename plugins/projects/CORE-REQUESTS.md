# What Projects needs from the core

Each entry says what is missing, why, and what it could look like. Until an entry arrives, Projects does without it; nothing here is built around the platform. Checked with SDK 9e4384e and a.cloud 52ea6e80.

## Page elements

| Missing | Why | Could look like |
| --- | --- | --- |
| `RichText` with `onSave`: what is being written is lost without a question | `Page.unsaved` asks before leaving, but a comment or a description that is open in the compact field tells neither the page nor `PageGuard` of its text (`ui/RichText/field/RichField.tsx`, `onChange: () => undefined`), so a link, the way back or a reload drops it. Projects asks for the issue being created, rules, forms and the details of a project (`page/unsaved.ts`). | the field counts as typing for `PageGuard`, or an event `editing: boolean` |
| **Fault:** the focus is lost after a choice | `ui/kit/Select.tsx` opens its menu with `restoreFocus={false}`: after Escape or a choice in a compact `Select` or one in a `Property` the focus is on the body, and a person without a mouse starts at the top of the page again. | back to the button |
| **Fault:** the focus is lost after a dialog with `autoFocus` | `useReturnFocus` remembers what has the focus when the dialog opens, and a field with `autoFocus` has it by then, so nothing gets it back. Projects dropped `autoFocus` where the field is the first one, which the dialog chooses by itself; it is left where a `Select` stands before it, as in "Link". | remember before the children are drawn |
| **Fault:** the focus is lost after a dialog opened from a menu | "More", then "Share" on a saved filter: the field in the dialog has the focus, but after Escape it is on `main` and not on the button of the menu. | give it to the button that opened the menu |
| `Page search`: commands are kept only when their label holds the typed text | While a query such as `assignee = jon` is written, the page suggests how it goes on. The bar throws those away, so ours read "Jonas Brandt · assignee = jon". A query over 500 letters does not fit and gets a field of its own on the page. | `commands` marked `always`, `value` up to 2,000 letters |
| `copy` takes 2,000 letters | Release notes of a larger release cannot be copied with one press. | up to 20,000, as in `TextField` |
| A handler is not told which properties a visit asks for | `visit(…, { only: ['panel'] })` sends less, but the handler still works out the whole board of 2,000 issues, 250 ms, and the SDK throws it away. | `pages::wants("board")`, true when the visit names no properties |
| A `Board` takes 2,000 cards | A board of a large team in Jira shows up to 5,000 issues. The answer has room for about 3,000 short ones, the element stops at 2,000. | 5,000 cards, drawn only where they are seen |
| `Board`: left and right without a card in hand | Up and down walk a column, left and right do nothing, so the next column takes Tab. Moving a card with space and the arrows works and is said aloud. | the card at the same height beside it |
| `SidePanel` over the page between 768 and about 1100 px | At 768 px an open issue leaves about 90 px for the list, all titles disappear. | cover the page as on a phone until the page keeps 560 px |
| `Timeline`: a pale bar, dragging in an empty line, a text on a link | Dates that come from the sprint look like real ones, issues without dates cannot get them on the plan, and a red line does not say what is wrong. | `soft` on a row, `onSpan(row, start, end)`, `title` and `tone` on a link |
| `Chart`: a mark for today | The days of a sprint and what changed on them. | `marks: [{ at, label }]` |
| A page that fills the screen, `Chart` with a height | A wallboard on a television keeps the empty side bar and the search on top, and charts stay as low as on a desk. | `Page bare`, `Chart height: 'fill'` |
| `Tag` that gets shorter in a narrow `Property` | The long name of a goal ran out of the side column; it is a list row now. | truncate with the full text on hover |
| Marks at the bottom right of a card | Points and age belong there; now they stand beside the person at the top. | `end` beside `marks` |
| Columns in a `List` | Epic, status and points should stand below each other, and titles should start at one place. Projects fills labels with spaces, measured for Inter (`page/columns.ts`); it goes when lists can do it. A `Table` has columns but no dragging and no entry line. | `List columns={[{ key, width }]}` for the marks of its rows |
| `Section` with `facts` in a narrow window | At 375 px, `facts` and `actions` stay beside the heading and squeeze the hint to one word per line. | `facts` below the heading when the section is narrow |
| A menu on the cards of a `Board` and on `ListItem` | Assign, flag, label, to the top, copy the address: in Jira all of it is on the card and on the row. `ListItem actions` are signs, five at most, beside the menu of the list. | `menu: [{ id, label }]` on cards and rows, `onAction`, also with a right click |
| A bar that floats while rows are chosen | It stands above the list now and pushes it down by one line with the first check. | `actions` of a chosen `List` or `Table`, at the bottom |
| Lines between cards of a `Board` | The sprints of a plan say "HARB-14 comes later" on the card; Jira draws a line from card to card. | `links: [{ from, to, tone }]` |
| `Timeline`: links of folded rows | A link between two folded children is drawn between their parents and turns red by the parents' dates, though the children fit. | colour by the rows the link names |
| A `Section` that folds | "Details" of an issue opens and closes with an action at the right of its heading. | `folded`, `onFold`, arrow before the title |
| New values in a `MultiSelectField` | A new label needs its own field. | `onCreate(text)` |
| "From Projects" on every page | Says nothing to a person who just chose Projects. | only where content comes from another plugin |
| Longer messages between page and host | A backlog stops at about 1,800 rows with "message too large"; Projects shows at most 1,500. | parts, or 4 MiB |
| One word mark that gets shorter, not drawn over the next one | In a narrow `Table` cell several `text` marks overlap, seen at 375 px. Key and summary are one text now. | `text` marks truncate, the last one takes the room |
| Same start for all values in `Property` | `Avatar` starts 8 px before a `Select`, a `TextField` 3 px after it. | in the host |
| `placeholder` of a `TextField` with `onChange` | It is in the contract but only drawn for fields with `onCommit`. | in the host |
| **Fault:** the focus is lost after Enter in a cell of a `Table` | Seen on 2026-12-25 with server 4e3818f9: a number is typed into a cell with `edit`, Enter saves it, and the focus is on the body (`useCommitting.ts` leaves the field), so whoever fills a column by keyboard begins at the top of the page after every value. | mended in `core-fix/keys`, waits for the next pair |
| Choices in the cell of a `Table` | Status, assignee and priority change in the cell of a list, as in the yardstick; `edit` gives a field for text only. A day is typed as text too. | `cell: { text, edit: true, options }` and `edit: 'date'` |
| `Calendar`: the end of a bar in the month | It can be stretched with Shift, Alt and the arrows, not with the mouse. In the list on a phone a bar of ten days stands there ten times, each with "All day"; Projects keeps its own list there. | a handle at the end of a bar; `list` names an entry once, with its days |
| `ListItem` breaks into two lines by itself | `Item` in `ui/List.tsx` is `flex-wrap` with `basis-1/2` for the title: when the marks behind it need more than half of the row, they go below. Beside an open issue the backlog drops the epic and keeps one line from a window of about 1100 px on; at 1024 px the list has 350 px left and all rows break alike. A page cannot see the width, so it cannot drop the priority there. | `ListItem oneLine`, and `hideOnNarrow` on a mark, by the width of the list |
| Findings of `axe-core` inside elements | With 0.77.0 one is left of seven: `List selectable` has a box of 16 px and a bar of `Calendar` is 18 px high, WCAG 2.2 asks for 24. | mended in the elements, for all plugins at once |
| Columns that give way by room, not by window | `hideOnNarrow` works below 768 px only and every column has the same fixed width. At 768 px seven columns stay and the growing one, the summary, is cut to about 15 letters; the same happens in a table inside a half-wide section. | `hideOnNarrow` by the width of the table, a least width for the `grow` column, `width: 'small' \| 'normal'` per column |
| An empty `MultiSelectField` in a form | In a dialog it is 32 px wide while nothing is chosen, the other fields fill the line. In a section it fills the line too. | same width as `Select` |
| Sign that a tab bar goes on, on a phone | The tabs are cut without a hint. | in the host |
| Pages somebody opens without an account | A form for customers and a booking page need them; the SDK has `visitor()` and `is_anonymous`, but the server of our pair always hands over none (`page_wire.rs`). Forms work for everybody signed in until then. | a route marked as open, with a limit of calls per address |
| Hover text on a `ToggleChip` | Who gave a reaction; asked for in the review of bf202ba. Until then the names stand in the menu "React". | `hint` on `ToggleChip` |
| `RichText` in the letter of the page | The text of a comment runs in another letter than everything around it; the element draws it, the plugin cannot set it. | the letter of the page in fields and in read-only text |

## Data and server

| Missing | Why | Could look like |
| --- | --- | --- |
| Taking back what was told about one issue | A notice or an entry of the search is about the project, since an issue is no resource. When an issue is hidden or deleted, its notices stay. | a `topic` beside `about`, and `withdraw(topic)` |
| One question for all rights on a resource | "May I read, write, manage" are three calls; each host call costs about three statements. | `resource.my_actions()`, kept for the request |
| Cheaper host calls | A page with 25 calls spends about half of its time on the platform's own statements. Counted for the plan on server 52ea6e80, average of 12 calls: 16 statements of Projects and 213 of the platform, among them `SELECT now() = statement_timestamp()` 109 times (5 ms), the question for grants 25 times (4 ms) and the one for the schema 18 times; each is also a way to the database and back. | keep caller, grants and plugin for one request |
| Savepoints | A bulk change stops at the first refused statement. | `acloud::db::savepoint(|| …)` |
| Limits of one call | An import of 2,500 rows ends in "budget exhausted: calls to the platform", 500 rows already in "too much at once", though the test kit lets both pass. Ours goes in pieces of 200 now. Wanted: the limits written down in the guide, the same limits in the test kit, `publish_all` for events. |
| An index for a word inside a text | Searching a word in 10,000 issues reads every description and comment, about 35 of 113 ms, and grows with every issue. `pg_trgm` is on the server, but a plugin may not use it, and the test kit does not have it. Tried by hand on a copy of the tables: 28 ms become 10. | `gin_trgm_ops` allowed in migrations and there in the test kit, or `#[index(text)]` on a column |
| Mail in | Issues from mail. | event `mail.received` with an address per project |
| The time zone of a person who never chose one | `me().time_zone` is empty until somebody opens the profile, so "today" on the server is the day in UTC, while the page and the start page know the zone of the browser. | give the zone of the browser when the profile has none |
| `TestApp`: a time zone | `set_language` is there, `set_time_zone` is not, so what depends on the zone of a person can only be tried by hand. | `app.set_time_zone("America/New_York")` |

## Tools

| Seen | Effect |
| --- | --- |
| `Image` is as wide as its column | Files on an issue as small tiles need a height or a size, as in a strip of pictures. |
| `#[event]` asks for a `///` sentence, `xtask verify --rules plugin` forbids every comment | A plugin with an event can never be green. `comments` could let the line above `#[event]` pass, or the sentence becomes `#[event("…")]`. |
| `acloud-plugin migrate` counts from `schema.json` alone | After a migration written by hand it hands out the same number again: two files `0043_…` lay side by side, and `check` said "Everything fits". Taken by the lead session on 2026-12-24. |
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

**2026-12-25, one long word stops a page.** A text above the limit of a mark (200), a label (100) or a title (500) stops the whole app page with "Invalid length: Expected <=200 but received 208". One title of a person, not a fault of the app, is enough, and a test with short data does not show it. Projects shortens everything itself now. Better for every app: the kit shortens what is only shown, with "…", and refuses only what is a key, an address or a value.
