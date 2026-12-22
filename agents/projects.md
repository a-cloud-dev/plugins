# Projects: from the original app to the scope of Jira

Owner, 2026-12-22: "es fehlen noch viele features das ist jira". The goal is a full Jira replacement, with the look of the original Projects app.

Check each entry against the code before building it: this list was written from the tables and routes of the backend, not from a full test of the app.

## Stage 1: everything the original app has gets a screen

The backend exists. Screens missing on 2026-12-22: backlog and sprints, list with query bar and bulk edit, roadmap, releases, reports, dashboards, search with saved filters, settings (members, columns, workflow, custom fields, components, automation), import and export, "Your work". Missing in the issue: formatted text, attachments, compact fields, inline edit.

## Stage 2: daily work, as in Jira

1. Issue: clone, move to another project, convert to subtask and back, vote, comment visibility for a role, mention, history with old and new value, templates per issue type.
2. Board: several boards per project and boards over several projects (saved filter as source), swimlanes by epic, assignee, parent and query, limits per column with warning, card fields to choose, card colours, separate Kanban and Scrum boards.
3. Backlog: epics and versions panel, drag into sprints, parallel sprints, sprint goal, capacity against estimate, ranking of many issues.
4. Query language: functions (`currentUser()`, `openSprints()`, `startOfWeek()`), history (`was`, `changed`), sorting by custom fields, suggestions while typing, columns to choose and save, export of the result.
5. Keyboard for everything, bulk change with preview.

## Stage 3: administration

1. Workflow editor as a picture: states and transitions, conditions, validators, required fields per transition, actions after it, one workflow per issue type.
2. Issue types and hierarchy levels to define, field layout per issue type, required fields, default values.
3. Roles and permissions per action, issue security levels, shared configuration for several projects, project templates (Scrum, Kanban, bug tracking), archive.
4. Notification rules per project and person.

## Stage 4: planning and reports

1. Reports: burndown, burnup, velocity, cumulative flow, control chart, created against resolved, time in status, workload, time tracking per person, epic and version report.
2. Roadmap over several projects, dependencies as lines, capacity of teams, scenarios.
3. Dashboards: more gadgets, sharing, wallboard.
4. Goals and time sheets.

## Stage 5: automation and connections

1. Automation: triggers (event, schedule, field change, incoming call), conditions, branches over linked and child issues, actions, log of runs, templates.
2. Development: commits, branches, pull requests and builds from Gitea, GitHub and GitLab on the issue; key in a commit message moves the issue.
3. Forms for requests from outside the project, service desk with request types, queues and response times.
4. Issues from mail and chat, smart links in Wiki and Files, calendar subscription for due dates and sprints.
5. API and MCP tools for agents, webhooks, import from Jira (with history, attachments and sprints).

## What the platform must offer for this

- Tools for assistants and MCP, contributions to other apps (sidebar, smart links, commands).
- Incoming and outgoing calls for webhooks and development connections: http-client, secrets.
- Files including given folders, for attachments and import.
- Elements: rich text, file picker, date, properties, menus, table with chosen columns, timeline, charts, and a general graph editor for workflows.

## Rules

- A stage is finished when every entry has a test and was used once in the browser on the real server.
- Nothing is built only for Projects when another app needs it too: elements and services go to the platform.
