# What the platform and the SDK still lack for Projects

Ordered by importance. Each entry names the smallest general addition that would solve it.

## Functions that cannot be built yet

1. **Plugin pages for this app.** No screen of the native app exists yet. Addition: the elements the native screens need in `@a-cloud/ui`; the interface is a task of its own.
2. **AI tools and MCP.** The native "list issues", "create issue" and `list_my_issues` have no SDK form. Addition: `#[acloud::tool]` on a function, offered to the assistant and over MCP.
3. **Sidebar slot and contributions.** The slot `projects.issue.sidebar`, entity badges, smart links, the entity picker and "create issue" from mail, chat, file and wiki have no SDK form. The exported `get-many`, `search` and `create` exist. Addition: a way to declare an extension point and to contribute to one.
4. **Own notices page.** A plugin cannot list, count or mark as read what it sent. Addition: `notifications::mine(page)` and `notifications::read(ids)`, or drop the page in favour of the bell (ask the user). Muting per app is the platform's job and cannot be tested here.
5. **Usernames.** `@name` and `assignee = name` match the display name (mentions without spaces), so two people with one name are both matched. Addition: a unique handle on `Party`, or `directory::by_handle`.

## Limits that stop functions on a real server

The test kit does not count platform calls, so none of this is measured.

6. **256 platform calls in one chain, SQL included.** CSV import needs more than five calls per row, so it fails after a few dozen of the 1000 rows it accepts. Bulk edit of 100 issues, rules on many issues and a dashboard with 20 gadgets are at risk. Reminders are sent 40 at a time for this reason. Addition: SQL not counted as a hop, or a batch call for inserts.
7. **No savepoints.** A bulk edit or an import row that fails halfway keeps the changes made before the failure. Addition: `acloud::db::attempt(|| ..)`.
8. **No statement built at run time.** The query language is turned into a JSON value that one fixed statement reads, limited to 64 alternatives ("the query is too complex"), and no index helps it. Addition: a statement builder from `&'static str` fragments with bound values.
9. **Results of 512 KiB and 5000 rows, request bodies of 256 KiB.** Large boards need paging in the interface; the import reads the body as a `Blob`. Performance with 1000 projects and 100000 issues is not measured.

## Rights and data

10. **Attached files per reader.** The test kit shows every file to everyone, so "a hidden file shows no name" has no test. Addition: owners and shares for stand-in files.
11. **Last administrator.** When the only administrator is removed from the platform, the project has none. Addition: an event before removal, or an administrator action "take over" for orphaned resources.
12. **Removed groups.** The plugin relies on the platform to end the grants of a removed group. The test kit does not show it.
13. **IAM deny rules, two tenants.** The test kit has one tenant and no deny rules, so those native tests are not ported.
14. **Concurrency.** The test kit has one connection, so the tests for concurrent keys and concurrent ranking are not ported. Addition: a second session in the test kit.

## Awkward in the SDK

15. `acloud migrate` writes no `ON DELETE`, no unique key over several columns and no index; the migration is written by hand. `schema.json` then does not describe it.
16. The server refuses `ON DELETE SET NULL (column)` ("the function null is not allowed"), which the test kit and `acloud check` accept. The code clears these columns itself. Addition: run the server's statement check in `acloud check` and in the test kit.
17. `Response` cannot be named from `acloud::testing`; tests import `acloud::http::Response`.
18. `FromRow` stops at eight columns; wider rows come back as `jsonb_build_object`.
19. Exported types have no `u8`, and person ids are strings, so `priority` is `u32` and `assignee` is `option<string>` instead of the planned `u8` and `u64`.
20. An export module cannot be called `api` inside `api.rs` without a lint warning, and `Failure` is a reserved name.
