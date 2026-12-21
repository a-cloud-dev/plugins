# Projects

![Projects icon](assets/icon.svg)

Plan, track and ship team work natively inside **a.cloud** — with Scrum & Kanban boards, sprints, roadmaps, velocity reports, JQL-style issue search and rule automations that stay deeply connected to Drive, Wiki, Chat, Mail and the built-in AI Assistant.

![Projects board in a.cloud](docs/board.webp)

> **Interactive preview:** Watch the board walkthrough in [`docs/demo.mp4`](docs/demo.mp4) (also playable directly inside the a.cloud Plugin Store).

## Highlights

- **Kanban & Scrum Boards** — drag-and-drop columns, WIP limits, swimlanes, quick filters and full Dark Mode support.
- **Backlog & Sprint Planning** — prioritize epics, estimate story points, manage releases and track active sprints.
- **Roadmap & Analytics** — visual timeline across epics plus burndown, cumulative flow and team workload reports.
- **Query Language & Bulk Actions** — autocomplete filters (`project = WEB AND status = "In Progress"`), saved shared filters and bulk edits.
- **Automation Rules** — trigger automatic assignments, priorities, labels, comments or outbound plugin events on issue creation or status transitions.

## Suite Integration

| Connected App | How Projects integrates |
| --- | --- |
| **Files & Office** | Attach Drive files directly to issues and preview them inline. |
| **Wiki** | Link specifications and meeting notes to issues with one click. |
| **Chat & Mail** | Turn messages into issues or share issue cards straight into rooms and emails via Connect. |
| **AI Assistant** | Query assigned tasks (`list_my_issues`) and create new issues (`create_issue`) with interactive entity cards. |
| **Third-Party Plugins** | Materialized badges (`PluginEntityBadges`) and sidebars (`projects.issue.sidebar`) for GitHub PRs, CI status and invoices. |

## Extension contracts

See [Projects extension contracts](contracts/README.md) for the experimental WIT API and the Projects-owned issue sidebar.

## Gallery

### Dark Mode Board

![Projects board in dark mode](docs/board-dark.webp)

### Backlog & Sprints

![Project backlog](docs/backlog.webp)

### Roadmap & Reports

![Project roadmap](docs/roadmap.webp)

![Project reports](docs/reports.webp)

## Security, Permissions & Network Zones

- All project, sprint and issue data stays on your self-hosted a.cloud PostgreSQL database.
- Fine-grained project roles (`Viewer`, `Member`, `Admin`) govern every read and write operation.
- Network-Zone exposure policies in `/admin/network` let administrators restrict Projects to `vpn` or `admin` zones while hiding or locking issue metadata on clearweb.
