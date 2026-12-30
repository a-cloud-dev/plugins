# Org chart: status

Branch `app/orgchart`, folder `plugins/orgchart`. Order: `agents/orgchart.md` on `lead/briefs`.

## State

Design written, building step 1 and 2.

## What people do most, in order

1. Find somebody by name, title or department, and see who leads them.
2. Look at one person's card: what they do, how to reach them, who stands in for them.
3. Walk up and down from one person to the next.
4. See a whole department.
5. (Few people) Move somebody to another lead, change a title, add somebody new, open a position.
6. (Few people) Bring the list from the personnel program again, and see first what would change.
7. (Few people) Print the chart or put it into a presentation.

## Table of functions

Measured against the public help pages of Personio (org chart), Pingboard/Workleap and Microsoft (Org Explorer, Organization tab of Teams). Most needed first.

| Function there | Here | When, or why not |
| --- | --- | --- |
| Tree from the top, branches open and close | step 1 | |
| One person in the middle with leads, peers and reports (Microsoft) | step 1 | |
| Search by name | step 1 | also by title and department |
| Card with title, department, place, lead, contact | step 1 | |
| Number of reports, direct and all (Microsoft) | step 1 | |
| View by departments (Personio) | step 1 | |
| List to filter (Personio, Pingboard) | step 1 | |
| Dotted line to a second lead (Personio, Pingboard) | step 1 shown, step 2 kept | |
| Open positions in the chart (Pingboard) | step 2 | |
| Assistant of a manager (Pingboard) | partly | a deputy is named on the card; a place of its own beside the lead: later |
| Import from a table (Pingboard) | step 2 | CSV and Excel |
| Move by dragging | step 2 | with undo |
| Changes that begin on a day | step 2 | |
| Who may see and change it | step 3 | |
| Fields only some may see (Personio) | step 3 | |
| Picture and PDF of the chart (Personio) | step 4 | |
| Pictures of people | no | needs the core, see below |
| Draft of a new structure to compare (planning) | later | a change with a day covers the common case |
| Birthdays, new-hire notices, praise | left out | it is not a personnel file |

## Design on one page

**The tree is made of positions, not of people.** A position has a title, a department, a lead, a second lead and a deputy, and none, one or several people. So a person who is gone leaves an open position, and the team stays where it was.

| Table | Holds |
| --- | --- |
| `chart` | one company or tree: name, time zone, what is allowed |
| `seat` | a position: title, department, place, lead, second lead, deputy. Removed ones are only marked, so undo brings them back |
| `holder` | who sits there: account or only a name, address, phone, place, first day |
| `profile` | title and department of people with an account, until the core keeps them. Only `src/profile.rs` knows this table |
| `change` | who changed what and when, with the position before and after. Undo and history are made of it |
| `planned` | a change that waits for its day |
| `import` | a file that was read and not yet taken over |

Every change, by form, by dragging, by import, by its day or by undo, goes one way: `src/write.rs` gets how the positions shall look, locks the chart, checks for circles, writes, and notes before and after.

**Rights.** A chart is a thing of the platform with `view`, `edit` and `share`. It begins as visible to everyone; whoever has `share` narrows that. Who may not see it gets "not found". A lead may be allowed to change what is below them, and everybody their own phone and place.

**Screens.** One strip at the side (at the foot on a phone): Chart, Departments, People, Changes. The card is a side panel. On a phone the chart is a list to walk through. Search is the field in the bar of a.cloud.

**Speed.** The page gets the whole chart once, as columns of numbers and names; the surface draws only what is in sight.

## Decisions I took, with the question open for the lead

- **Who begins a chart:** administrators of a.cloud. Otherwise anybody could publish "the company" to everyone.
- **One person has one position in a chart.** For a second task there is the second lead, or a second chart.
- **An empty cell of an import changes nothing.** So a file without phones does not delete phones.
- **Departments are words, not things of their own**, as in the profile of the core. The lead of a department is who stands highest in it.

## Needs from the core

- `directory.positions` and `profiles.set-position` in the SDK (known, comes with 0.8.4).
- **The picture of a person** by their id, for `Avatar`, avatar marks and a surface. Now only initials can be drawn. Also for Chat, Contacts, Projects.

## Needs from the kit

Nothing yet.
