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

## Where the things we ship come from

| Thing | Source | Licence |
| --- | --- | --- |
| Icon, `assets/icon.svg` | drawn for this app, five rectangles, in this repository since its first version | as this repository, AGPL-3.0 |
| Pictures of the listing, `assets/*.webp` | taken of Projects itself, with invented people and issues | as this repository |
| Templates, their steps and example issues, `src/project/templates` | written for Projects in both languages; no text is taken from another product | as this repository |
| Texts, rules offered as a start, gadgets | written for Projects | as this repository |
| Icons inside the pages | none of our own, only names of the icons of `@a-cloud/ui` | with the platform |

Projects ships no fonts, sounds, word lists or lists of holidays: the days off of a project are entered by its people. The names of GitHub, GitLab, Gitea, Forgejo, Jira and Trello stand only where something is connected or imported; their logos are not used.

A new project can start with example issues, so that every screen has something to show.

[SCORECARD.md](SCORECARD.md) lists what works and what is missing. [CORE-REQUESTS.md](CORE-REQUESTS.md) lists what the platform would have to offer for the rest.
