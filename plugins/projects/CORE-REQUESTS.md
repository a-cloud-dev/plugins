# What Projects needs from the core

Each entry says what is missing, why, and what it could look like. Until an entry arrives, Projects does without it; nothing here is built around the platform. Checked with SDK 25bc533 and a.cloud 49d1ecae.

## First of all

| Missing | Why | Could look like |
| --- | --- | --- |
| **Fault:** the test kit lets everybody read the shares | On the server `Resource::shares` needs the right `share` (`authorization/mod.rs`), in the test kit it needs nothing. A page that called it was green in 125 tests and refused every member who is no administrator. | `testing/sharing.rs` asks for `share` as the server does |
| Who holds a right on a thing | An assignee field needs the people of a project, and members may not read the shares. Projects now keeps a list of the people whom an administrator added, and asks `who_may` about them and about those who have or reported an issue. Members of a group are missing until they get their first issue, unless they are among the first 20 of the directory. | `resource.people(action, text, limit)` for everybody who may `view` it |

## Page elements

| Missing | Why | Could look like |
| --- | --- | --- |
| An empty `RichText` that looks like a field | Without a value it is a line of grey text, for the description and for a comment (review round 4). `List` around it is refused by the strict check. | an edge and the background of a field while it is empty |
| `SidePanel` over the page between 768 and about 1100 px | At 768 px an open issue leaves about 90 px for the list, all titles disappear. | cover the page as on a phone until the page keeps 560 px |
| `Timeline`: a pale bar, dragging in an empty line, a text on a link | Dates that come from the sprint look like real ones, issues without dates cannot get them on the plan, and a red line does not say what is wrong. | `soft` on a row, `onSpan(row, start, end)`, `title` and `tone` on a link |
| `Chart`: a line in steps, a mark for today | Points left in a sprint fall at once, not slowly. | `curve: 'step'`, `marks: [{ at, label }]` |
| A page that fills the screen, `Chart` with a height | A wallboard on a television keeps the empty side bar and the search on top, and charts stay as low as on a desk. | `Page bare`, `Chart height: 'fill'` |
| `Tag` that gets shorter in a narrow `Property` | The long name of a goal ran out of the side column; it is a list row now. | truncate with the full text on hover |
| Marks at the bottom right of a card | Points and age belong there; now they stand beside the person at the top. | `end` beside `marks` |
| Columns in a `List` | Epic, status and points should stand below each other, and titles should start at one place. Projects fills labels with spaces, measured for Inter (`page/columns.ts`); it goes when lists can do it. A `Table` has columns but no dragging and no entry line. | `List columns={[{ key, width }]}` for the marks of its rows |
| A `Section` that folds | "Details" of an issue opens and closes with an action at the right of its heading. | `folded`, `onFold`, arrow before the title |
| Marks in the head of a `Section` | Points per person stand in their own line below the sprint. | `Section facts`, announced |
| New values in a `MultiSelectField` | A new label needs its own field. | `onCreate(text)` |
| "From Projects" on every page | Says nothing to a person who just chose Projects. | only where content comes from another plugin |
| Longer messages between page and host | A backlog stops at about 1,800 rows with "message too large"; Projects shows at most 1,500. | parts, or 4 MiB |
| One word mark that gets shorter, not drawn over the next one | In a narrow `Table` cell several `text` marks overlap, seen at 375 px. Key and summary are one text now. | `text` marks truncate, the last one takes the room |
| `SearchField` that takes the room | It is always 240 px wide, so a query like `status was "To Do" AND priority changed AFTER -30d` shows its last 20 letters. The page repeats a long query in full below the field. | `wide`, or the full line when it stands alone in a `Stack` |
| **Fault:** a `ListItem` on a phone loses its title | The room for `actions` is kept free although they are not visible, and `meta` and `trailing` never shrink. With four actions, a progress bar and a chip the title is 0 px wide at 375 px and the texts lie over each other. Projects now uses two actions and puts the numbers into `description`. | below 768 px `meta` goes under the title and more than one action becomes a menu; the title keeps at least half |
| A title for the browser tab | `Page title` is also the heading, so board, backlog and list of a project are all called "Harbour website" in the tab and for a screen reader. | `Page tabTitle` |
| `Select` that shows its colour when closed | The status is the most used control of an issue and looks like any other choice. | keep `signal` on the closed control |
| Same start for all values in `Property` | `Avatar` starts 8 px before a `Select`, a `TextField` 3 px after it. | in the host |
| `placeholder` of a `TextField` with `onChange` | It is in the contract but only drawn for fields with `onCommit`. | in the host |
| Entry line inside a `Board` column and at the end of a `Table` | Quick entry stands above the board, not in the column that was pressed. | `onQuickAdd(column, text)` |
| Colour on a card of `Board` | Card colours by type, priority or query. | `card.colour` |
| Days in a column on a card | Dots for how long a card rests. | a `dots` mark |
| Fields in the cells of a `Table` | A time sheet is filled by typing into the cell of a day. Now a row opens a line of fields above the table. | `cell: { edit: true, text }` and `onEdit({ row, column, text })` |
| A face that can be pressed | People above a board are shown as their pictures, pressed to filter. `ToggleChip` has only words. | `ToggleChip mark={{ kind: 'avatar', … }}` |
| Is this a narrow screen? | Details are open on a wide screen and closed on a phone. The page runs in a worker without `screen`, so it asks `navigator.userAgent` for a phone; a narrow window is not noticed. | `useNarrow()` |
| `Calendar`: a month and a week | The month is a `Table` with a row per line of bars. Bars are arrows from cell to cell, nothing can be dragged, no day can be pressed to create, and at 768 px Saturday and Sunday need scrolling. The week is a `Board` with seven columns of 256 px, of which about five fit in 1440 px. | `Calendar view days entries={[{ id, title, from, until, signal, to }]} onMove onSpan onAdd` |
| **Fault:** an empty column of a `Board` takes a card only in its top 64 px | The grey column is as tall as its neighbours, but the part that listens for the drop has `min-h-16` (`resources/js/ui/BoardColumn.tsx`). A card dropped in the middle of an empty column falls back without a word. Seen on the board and in the week of the calendar, a.cloud 49d1ecae. | the listening part fills the column |
| Graph editor | Drawing a workflow. | `Graph nodes edges onMove onConnect` |
| Columns that give way by room, not by window | `hideOnNarrow` works below 768 px only and every column has the same fixed width. At 768 px seven columns stay and the growing one, the summary, is cut to about 15 letters; the same happens in a table inside a half-wide section. | `hideOnNarrow` by the width of the table, a least width for the `grow` column, `width: 'small' \| 'normal'` per column |
| An empty `MultiSelectField` in a form | In a dialog it is 32 px wide while nothing is chosen, the other fields fill the line. In a section it fills the line too. | same width as `Select` |
| **Fault:** `useCall` loses the reason of a refusal | A handler that returns `Error::invalid("Needed first: Due date.")` answers a call with `{"code":"invalid","message":"Needed first: Due date.","field":""}`, but `resources/js/http/pluginCall.ts` reads only `errors` and hands the page `{ call: 'invalid' }`. Seen with a.cloud 2f877ebd. `visit` shows the reason. The page says "This was refused" until then, in quick entry, filters, sharing, import, bulk change and moving. | `message` as the error of `field`, or of `call` when there is none |
| Focus for a `RichText` from the page | Key `m` to comment, as in the yardstick. | `autoFocus` or `open` |
| Sign that a tab bar goes on, on a phone | The tabs are cut without a hint. | in the host |

## Data and server

| Missing | Why | Could look like |
| --- | --- | --- |
| One question for all rights on a resource | "May I read, write, manage" are three calls; each host call costs about three statements. | `resource.my_actions()`, kept for the request |
| Cheaper host calls | A page with 25 calls spends about half of its time on the platform's own statements. | keep caller, grants and plugin for one request |
| Savepoints | A bulk change stops at the first refused statement. | `acloud::db::savepoint(|| …)` |
| Files service | Issue attachments cannot point to a file in Drive. | in work |
| HTTP client and secrets | Webhooks and development links. | in work |
| Tools for the assistant | "Create an issue", "my open issues" from chat. | `#[acloud::tool]` |
| Mail in | Issues from mail. | event `mail.received` with an address per project |
| Upload over 1 MiB for an import | A CSV with 10,000 issues has about 2 MiB. | stream of an upload |

## Tools

| Seen | Effect |
| --- | --- |
| Installing takes over 30 s while the machine is busy | `acloud-plugin dev` says "Server Error" although the install would finish. |
| First view right after an install under load | "This app page stopped". It has not come back with the release server. |
| The test kit has one organisation and one connection | Two people who change the same rank at the same time cannot be tested. |
