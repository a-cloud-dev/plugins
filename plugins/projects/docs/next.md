# Where the interface stands

Ported: frame, project directory, board, issue panel and issue page, backlog with sprints. CSV import works on the server side and has a page route (`POST /{project}/import`), its dialog is not built.

Still to build, in this order: list with query bar and bulk edit, roadmap, releases, reports, dashboards, search with "Filters" in the navigation, "Your work", settings, import dialog. Each adds its tab in `page/header.tsx` or its entry in `page/shell.tsx`. `/` must then lead to "Your work" instead of the directory. After the last screen: remove the native code in `src`, update README, CHANGELOG and `native.toml`, then check the list in `.local-ci/plans/apps/projects-jira.md` against the code and correct it.

## Next screen: list with query bar (tab "Issues")

Native sources: `src/features/ui/ListView.tsx`, `IssueTable.tsx`, `QueryBar.tsx`, `BulkBar.tsx`, `FilterDialog.tsx`, `ShareFilterDialog.tsx`, `ImportDialog.tsx`, `src/pages/List.tsx`.

Backend that exists:

- `search::run::search(query, offset, limit)` returns `IssuePage {issues, total}`; `search::check(query)` returns the error of a query. The project tab always adds `project = KEY`.
- `issue::bulk::run(&Bulk)` changes up to 100 issues and returns `changed` and `failed`.
- `search::filters`: create, update, remove, shares, share, unshare.
- `transfer::export::csv(query)`; `transfer::import::from_file(project, file)`.

To add:

- View `ProjectIssues {frame, project, config, result, q, offset, error, panel}` and `GET /{project}/issues` in `src/screens`.
- One route for bulk changes and one for filters, each with a tagged `op` body like `SprintOp`.
- The export as a file of the page (`FileLink`): the CSV has to be stored as a blob and handed to the view.
- Page: `SearchField` with submit, `Select compact` for the grouping, `Menu` with checked entries for the columns, `FileField` for the import.

Likely missing element: a table with chosen columns, sorting by column head and a check box per row. Without it the rows are a `List`; check the elements of the finished SDK first.

## Stage 2 and 3

A board is its own row (`board`: source query, settings, optional project), columns belong to a board and statuses reach them through `column_status`, a sprint belongs to a board. The code still uses the one board each project gets. Not yet in the tables, but addable without a rewrite: a workflow per issue type (`transition` would name a workflow), a field layout per type, roles with single actions.

## Building and looking at it

- The Rust SDK comes from `sdk-types` (`sdk/projects-gaps`), the page elements from `sdk-pages/ui` (`sdk/page-elements`). Once both are in one SDK, `Cargo.toml` and `package.json` point there.
- `acloud build`, `cargo test` (with `DATABASE_URL`), `npm test`.
- Pictures: the mock server of a `server` checkout with `vite build`, its `resources/mock/plugins.ts` replaced by one that serves `target/acloud` and page data dumped from the test kit. They lie in `.local-ci/plans/projects-ui/`.
