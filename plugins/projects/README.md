# Projects

Plan and follow work inside a.cloud: issues with a workflow, boards, backlog and sprints, releases, a query language, reports, dashboards, rules and reminders. In English and German.

## What is where

| Folder | Content |
| --- | --- |
| `src/tables` | the tables; `migrations` is made from them with `acloud-plugin migrate <name>` |
| `src/issue`, `src/planning`, `src/project`, `src/search`, `src/personal` | what the plugin does |
| `src/code` | what GitHub, Gitea, Forgejo and GitLab report |
| `src/screens`, `src/http_api` | pages and the interface for other programs |
| `page` | the pages, built only from `@a-cloud/ui`; `page/messages` holds the texts |
| `tests` | tests against a real PostgreSQL |

## Work on it

```bash
npm ci
```

```bash
acloud-plugin dev
```

```bash
acloud-plugin check && acloud-plugin test && acloud-plugin build
```

A new project can start with example issues, so that every screen has something to show.

[SCORECARD.md](SCORECARD.md) lists what works and what is missing. [CORE-REQUESTS.md](CORE-REQUESTS.md) lists what the platform would have to offer for the rest.
