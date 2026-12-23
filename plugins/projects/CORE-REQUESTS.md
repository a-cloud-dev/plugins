# What Projects needs from the core

Each entry says what is missing, why, and what it could look like. Until an entry arrives, Projects does without it; nothing here is built around the platform. Checked with SDK 34dc9c7 and a.cloud 2f877ebd.

## First of all: room for the page

The page may have 100,000 bytes when compressed. Projects has 99,800 (SDK 34dc9c7, `ui/bin/build.mjs`): about 44 KB are React and its reconciler, 12 KB the texts in both languages, 43 KB the 13 views. The texts are already stored as pairs, which saved 2.3 KB. **Every further function with a screen stops here.** In order of what helps most:

| Missing | Why | Could look like |
| --- | --- | --- |
| React and the building blocks from the host | Every plugin carries the same 44 KB and every page loads them again. | the host gives `react`, `react/jsx-runtime` and `@a-cloud/ui`; the build marks them external |
| Parts that load when they are opened | Settings, rules, import and board setup are a third of the code and are opened once a month. | `views: { ProjectSettings: () => import('./settings.tsx') }`, `splitting` in the build, the limit counts what the first view loads |
| Only the language of the person | Half of the texts are never read. | `messages` as one file per language |

## Page elements

| Missing | Why | Could look like |
| --- | --- | --- |
| Lists or tables whose rows can be dragged, inside and between sections | Dragging into a sprint is the main gesture of a backlog. Now a row has "Move" with a picker, and the "Plan" layout uses `Board`. | `Table` with `group`, `onReorder({ row, before, group })` |
| One word mark that gets shorter, not drawn over the next one | In a narrow `Table` cell several `text` marks overlap, seen at 375 px. Key and summary are one text now. | `text` marks truncate, the last one takes the room |
| A quiet second line in a cell, or `below` on a phone | The status needs its own column on a phone, so the summary has about 130 px. | `cells: [{ text, below }]` |
| The open row in a `Table` | With the issue beside the list, nothing shows which row is open. `ListItem` has `selected`. | `Table current="id"` |
| `SearchField` that takes the room | It is always 240 px wide, so a query like `status was "To Do" AND priority changed AFTER -30d` shows its last 20 letters. The page repeats a long query in full below the field. | `wide`, or the full line when it stands alone in a `Stack` |
| **Fault:** a `ListItem` on a phone loses its title | The room for `actions` is kept free although they are not visible, and `meta` and `trailing` never shrink. With four actions, a progress bar and a chip the title is 0 px wide at 375 px and the texts lie over each other. Projects now uses two actions and puts the numbers into `description`. | below 768 px `meta` goes under the title and more than one action becomes a menu; the title keeps at least half |
| A title for the browser tab | `Page title` is also the heading, so board, backlog and list of a project are all called "Harbour website" in the tab and for a screen reader. | `Page tabTitle` |
| Shift to check a range in a `Table` | Checking 30 issues takes 30 clicks or all of them. | in the host, no interface |
| `Select` that shows its colour when closed | The status is the most used control of an issue and looks like any other choice. | keep `signal` on the closed control |
| Same start for all values in `Property` | `Avatar` starts 8 px before a `Select`, a `TextField` 3 px after it. | in the host |
| `placeholder` of a `TextField` with `onChange` | It is in the contract but only drawn for fields with `onCommit`. | in the host |
| Entry line inside a `Board` column and at the end of a `Table` | Quick entry stands above the board, not in the column that was pressed. | `onQuickAdd(column, text)` |
| Colour on a card of `Board` | Card colours by type, priority or query. | `card.colour` |
| Days in a column on a card | Dots for how long a card rests. | a `dots` mark |
| Chart: lines, bars, areas | Burndown, velocity, cumulative flow and control chart are lists of numbers today. | `Chart kind series` with a table for screen readers |
| Timeline with bars, dependencies and zoom | The roadmap is a board of months. | `Timeline rows bars links onMove` |
| Graph editor | Drawing a workflow. | `Graph nodes edges onMove onConnect` |
| Columns that give way by room, not by window | `hideOnNarrow` works below 768 px only and every column has the same fixed width. At 768 px seven columns stay and the growing one, the summary, is cut to about 15 letters; the same happens in a table inside a half-wide section. | `hideOnNarrow` by the width of the table, a least width for the `grow` column, `width: 'small' \| 'normal'` per column |
| An empty `MultiSelectField` in a form | In a dialog it is 32 px wide while nothing is chosen, the other fields fill the line. In a section it fills the line too. | same width as `Select` |
| Actions in the header of a `Section` | "Start sprint" stands in its own line under the title. | `Section actions` |
| A colour choice | The project colour is a list of colour names. | `ColourField` |
| **Fault:** `useCall` loses the reason of a refusal | A handler that returns `Error::invalid("Needed first: Due date.")` answers a call with `{"code":"invalid","message":"Needed first: Due date.","field":""}`, but `resources/js/http/pluginCall.ts` reads only `errors` and hands the page `{ call: 'invalid' }`. Seen with a.cloud 2f877ebd. `visit` shows the reason. The page says "This was refused" until then, in quick entry, filters, sharing, import, bulk change and moving. | `message` as the error of `field`, or of `call` when there is none |
| **Fault:** a `RichText` with `onSave` opens without focus | After a click on "Add a comment" or on a description the editor is open, but the first letters go to the page and run its keys: an `s` opens the status picker. Seen with a.cloud 2f877ebd: `document.activeElement` stays `BODY` for more than 3 s. People have to click twice. | `Editing` in `ui/RichText/field/RichField.tsx` calls `engine.focus()` when it opens |
| Focus for a `RichText` from the page | Key `m` to comment, as in the yardstick. | `autoFocus` or `open` |
| Hotkeys with Ctrl or Cmd, and Enter inside a dialog with a text area | Ctrl+Enter to send. | `keys="mod+enter"` |
| Sign that a tab bar goes on, on a phone | The tabs are cut without a hint. | in the host |

## Data and server

| Missing | Why | Could look like |
| --- | --- | --- |
| `#[acloud::pages(part)]` in another file | The generated `acloud_route` is `pub(super)`, so all page routes must stand in one file. It has reached 380 of 400 lines. | generate `pub(crate)` |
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
