# What the platform and the SDK still lack for Projects

Ordered by importance. Each entry names the smallest general addition that would solve it.

## Functions that cannot be built yet

1. **Page elements.** The screens are being built; what is missing is listed in `ui-gaps.md`.
2. **AI tools and MCP.** The native "list issues", "create issue" and `list_my_issues` have no SDK form. Addition: `#[acloud::tool]` on a function, offered to the assistant and over MCP.
3. **Sidebar slot and contributions.** The slot `projects.issue.sidebar`, entity badges, smart links, the entity picker and "create issue" from mail, chat, file and wiki have no SDK form. The exported `get-many`, `search` and `create` exist. Addition: a way to declare an extension point and to contribute to one.
4. **Usernames.** `@name` and `assignee = name` match the display name (mentions without spaces), so two people with one name are both matched. A handle comes with `directory`.

The files service is also missing for plugins: a file the person picks can be attached on the page, but the server cannot read its name and size yet, so attaching is not finished. It comes with the files service. `FilePicker` answers with a number while the test kit names files with text, so the page route has no test.

## Limits that stop functions on a real server

The test kit does not count platform calls, so none of this is measured.

5. **A file is chosen, never posted.** A request body holds 256 KiB, so a CSV file up to 1 MiB and 1000 rows reaches the import only as a file picked on the page; the HTTP route takes at most 256 KiB.
6. **No savepoints.** A bulk edit that fails halfway keeps the changes made before the failure. Addition: `acloud::db::attempt(|| ..)`.
7. **No statement built at run time.** The query language is turned into a JSON value that one fixed statement reads, limited to 64 alternatives ("the query is too complex"), and no index helps it. Addition: a statement builder from `&'static str` fragments with bound values.
8. **Results of 512 KiB and 5000 rows, request bodies of 256 KiB.** Large boards need paging in the interface; Performance with 1000 projects and 100000 issues is not measured.

## Rights and data

9. **Attached files per reader.** The stand-in files of the SDK now have owners and shares (`give_file`, `share_file`, not yet in a commit of the SDK); the test "a hidden file shows no name" can be ported once they are.
10. **Last administrator.** When the only administrator is removed from the platform, the project has none. Addition: an event before removal, or an administrator action "take over" for orphaned resources.
11. **Removed groups.** The plugin relies on the platform to end the grants of a removed group. The test kit does not show it.
12. **IAM deny rules, two tenants.** The test kit has one tenant and no deny rules, so those native tests are not ported.
13. **Concurrency.** The test kit has one connection, so the tests for concurrent keys and concurrent ranking are not ported. Addition: a second session in the test kit.

## Awkward in the SDK

14. **Keys, indexes and `ON DELETE`** can be declared on the row type since `sdk/projects-gaps` (fa84a10); the hand-written migration does not use this yet.
15. The server refuses `ON DELETE SET NULL (column)`; the code clears these columns itself. The SDK now refuses the same statements locally.
16. Solved in the SDK (13164c1), not yet used here: `Response` in testing, sixteen columns per row, `u8` in offered functions, clearer names.
17. A plugin can have only one `#[acloud::pages]` module (a second one defines the page export twice). Addition: let several modules register handlers.
18. `generated.ts` has the addresses and table rows, not the view types, so `page/types.ts` repeats them by hand. Addition: generate the fields of `#[acloud::view]` structs.
19. `@a-cloud/ui` is a path dependency on the SDK checkout until it is published.
