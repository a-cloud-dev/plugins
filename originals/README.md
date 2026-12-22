# Originals

The apps that were built into a.cloud, parked as templates for the plugins that replace them. Nothing here is built, tested or released. Each folder keeps the paths the files had in a.cloud. Delete a folder when its plugin is finished.

All files were taken from `a-cloud-dev/a.cloud`, branch `platform2/release`, commit `c844fa9dde1a92d6e1b87f84d8f03e5bca9fa1ce`.

| App | Contains | Commit |
| --- | --- | --- |
| `projects` | What lay beside [plugins/projects/src](../plugins/projects/src): migrations, search indexer, API types, tests, jobs, listing, documentation, routes and feature map entries | c844fa9d |
| `wiki` | What lay beside [plugins/wiki/src](../plugins/wiki/src): migrations, search indexer, API types, tests, home widget, upload helper, listing, documentation, routes and feature map entries | c844fa9d |
| `mail` | Web mail: pages, features, texts, handlers, routes, API types, the mail store of the core with its migrations, the web part of `crates/mail`, tests, e2e | c844fa9d |
| `contacts` | Core module, pages, features, texts, handlers, API types, migrations, tests, e2e | c844fa9d |
| `calendar` | Core module with scheduling and sharing SQL, pages, features, texts, handlers, console, API types, migrations, tests, e2e | c844fa9d |
| `chat` | Core module, pages, features, texts, handlers, API types, migrations, tests, e2e. The core module and migrations belong to the Matrix server, which stays in a.cloud | c844fa9d |
| `calls` | Meet: core module, pages, features, texts, handlers, call tokens and rtc focus, API types, migrations, tests, e2e | c844fa9d |
| `tex` | TeX projects: handlers, API types, server test, the compiler service `crates/tex-compiler`, its container and compose file, documentation, and its workflow as the plain file `ci/tex-compiler.yml` | c844fa9d |
| `office` | Editors for documents, sheets, slides and PDF: `crates/office`, `crates/editor` (one session interface for all four), `crates/engines`, `crates/pdf`, the editing module of the core with its migrations, handlers, services, API types, features, `ui/editor`, texts, tests, e2e, documentation. Files outside these folders are full copies of shared files, to look up the office parts | 9f1d1155 |
| `shared` | Files in which several apps met: AI and MCP tools, search, home, shell, connect menu, app registry, shared texts and their tests | c844fa9d |

`crates/api/routes.toml` and `docs/feature-map.toml` inside a folder hold only the entries of that app.

Not copied, because it stays in a.cloud and plugins use it from there: the component library `ui` with its hooks, the rich text editor (`features/richtext`), collections and the DAV server, the mail protocol crate and the Matrix server.

The folder `pictures` of an app, where present, shows the native screens with invented data. It is the visual target for the plugin.
