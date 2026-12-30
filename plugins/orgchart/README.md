# Org chart

Who does what, in which department, and who leads whom. Yardsticks: the org chart of Personio, Pingboard and Microsoft.

## How it is built

The tree is made of positions, not of people. A position has a title, a department, a lead, a second lead, a deputy and a few roles, and none, one or several people. Whoever leaves the cloud leaves an open position, and the team stays where it was.

| Table | Holds |
| --- | --- |
| `chart` | one company or tree: name, time zone, what is allowed |
| `seat` | a position. Removed ones are only marked, so undo brings them back |
| `holder` | who has it: an account or only a name, with address, phone, place and first day |
| `profile` | title and department of people with an account, by chart and person |
| `change` | who changed what and when, with the position before and after. Undo and history are made of it |
| `planned` | a change that waits for its day: only what was changed, and by whom |
| `import` | a list that was read and not yet taken over, with the rows somebody marked as the same person. A workbook is kept as a plain table |
| `filed` | where somebody saved a chart in Files, so the same file is written again |
| `offered` | a picture or PDF made by the page, kept two hours for the download |

Every change goes one way, by form, dragging, import, its day or undo: `src/write.rs` gets how the positions shall look, locks the chart, looks for circles, and hands them to `src/keep.rs`, which writes 500 at a time together with their history.

## Rights

A new chart is private. It is shared with people or groups; "everyone" is refused because guests would be among them. Who may not see a chart gets "not found".

A lead may be allowed to change their part: phone, place and order of the people below them, with second lead and deputy from that part. People, titles, departments, roles and new positions are for those who may edit the whole chart. A route that writes begins with `access::locked`, which locks the chart first and asks for the rights then. A planned change is checked again on its day, with the rights its author has then.

## Limits

A cloud gives each request 1,000,000,000 units of computing, 512 KiB for the answer of a query and 1 MiB for a call or a page. So everything is read and written in parts by size, not by number, and a large chart reaches the page in parts (`GET /c/{id}/columns`, `page/shared/whole.ts`).

| | At most |
| --- | --- |
| Positions, people in a chart | 6,000 and 8,000 |
| Text of a list, of one change, of a chart | 2.5 MB, 5.5 MB, 7 MB |
| Excel | 8 MB, 5 MB unpacked, and together with 60 bytes for each cell 6.9 MB |
| Planned changes that wait | 200 |

Each is refused in words; `docs/limits.md` says it for people. The Excel limit was found with the build that is published: 5,000 rows with twelve full columns pass, 6,000 do not. The test kit does not count computing, so try `src/import`, `src/write.rs`, `src/state.rs` and `src/keep.rs` with a large list in a real cloud after a change.

## Parts

| Path | What is in it |
| --- | --- |
| `src/access.rs` | who may see and change what. Every route that reads begins with `access::open`, every one that writes with `access::locked` |
| `src/profile.rs` | the only place that knows where title and department of a person with an account are kept. When a.cloud lets apps declare fields of people, only this part changes |
| `src/state.rs`, `write.rs`, `keep.rs`, `edit.rs` | read positions, check and write them, what a form may ask for |
| `src/history.rs`, `planned.rs`, `later.rs`, `leaving.rs` | history and undo, changes with a day and what they hold, people whose account is gone |
| `src/belonging.rs` | the only place that says who belongs to a department, a team, a position or a role now |
| `src/api.rs`, `assistant.rs` | what other apps and assistants may ask, with the rights of whoever asks |
| `src/export.rs`, `filed.rs`, `offered.rs` | the list as CSV, saving into Files, what waits for its download |
| `src/import/` | read CSV and Excel, find the same people again, preview, take over |
| `src/find.rs` | what the search of the cloud knows |
| `src/columns.rs`, `card.rs`, `views.rs`, `screens.rs` | what the pages get. A chart travels as columns, not as objects |
| `page/` | the pages; `texts/` in English and German |
| `surface/` | the tree and the paper for print, PDF and picture. Lines are drawn on a canvas, only cards in sight are elements |

## Keys in the tree

Arrows, Home and End walk. Enter opens the card, `*` opens all beside, `m` moves, `n` adds somebody below, `e` edits, `+`, `-` and `0` zoom.
