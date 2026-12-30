# Org chart

Who does what, in which department, and who leads whom. Yardsticks: the org chart of Personio, Pingboard and Microsoft.

## How it is built

The tree is made of positions, not of people. A position has a title, a department, a lead, a second lead, a deputy and a few roles, and none, one or several people. Whoever leaves the cloud leaves an open position, and the team stays where it was.

| Table | Holds |
| --- | --- |
| `chart` | one company or tree: name, time zone, what is allowed |
| `seat` | a position. Removed ones are only marked, so undo brings them back |
| `holder` | who has it: an account or only a name, with address, phone, place and first day |
| `profile` | title and department of people with an account, until the core keeps them |
| `change` | who changed what and when, with the position before and after. Undo and history are made of it |
| `planned` | a change that waits for its day |
| `import` | a file that was read and not yet taken over |

Every change goes one way, by form, dragging, import, its day or undo: `src/write.rs` gets how the positions shall look, locks the chart, looks for circles, and hands them to `src/keep.rs`, which writes 500 at a time together with their history.

A cloud gives each request a fixed amount of computing. 6,000 positions can be read from a file, all changed and all undone in one request each; that is the most a chart holds. The test kit does not count this, so try a large list in a real cloud after a change to `src/import`, `src/write.rs` or `src/keep.rs`.

## Parts

| Path | What is in it |
| --- | --- |
| `src/access.rs` | who may see and change what. Every route begins with `access::open` |
| `src/profile.rs` | the only place that knows where title and department of a person with an account are kept |
| `src/state.rs`, `write.rs`, `keep.rs`, `edit.rs` | read positions, check and write them, what a form may ask for |
| `src/history.rs`, `planned.rs`, `leaving.rs` | history and undo, changes with a day, people whose account is gone |
| `src/import/` | read CSV and Excel, find the same people again, preview, take over |
| `src/find.rs` | what the search of the cloud knows |
| `src/columns.rs`, `card.rs`, `views.rs`, `screens.rs` | what the pages get. A chart travels as columns, not as objects |
| `page/` | the pages; `texts/` in English and German |
| `surface/` | the tree. Lines are drawn on a canvas, only cards in sight are elements |

## Keys in the tree

Arrows, Home and End walk. Enter opens the card, `*` opens all beside, `m` moves, `n` adds somebody below, `e` edits, `+`, `-` and `0` zoom.
