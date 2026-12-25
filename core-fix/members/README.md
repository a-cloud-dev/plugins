# core-fix/members

One wish (CR 6 of Wiki, also of Calendar and Projects), one commit for a.cloud (`a.cloud/`) on `platform2/core-fixes` 3b6c7207 and one for the SDK (`sdk/`) on `sdk/core-fixes` 3ec9f0b. They belong together. They do not need `nav-out` or `emoji`; only `feature-map.toml` may want both entries kept.

**Cause:** an app can share something with a group, but could not learn who is in it. So nobody in the group is told, and a list of guests or assignees cannot take a group.

**Now:** `directory::members(group, after, limit)` gives the people in the order of their ids, up to 200 a page. The guide, the change log and the stand-in (`add_group`, new `set_members` and `make_administrator`) have it too.

## Who may ask

Changed after your answer of 10:23:

- **A signed-in person:** the groups they are in. **An administrator:** all of them. Everybody else gets `Denied`, with the same answer for a group that does not exist, although `find` gives the names of all groups. Only an administrator is told `NotFound`. Who left the group may not read it any more either.
- **A job or an event handler** has no person. It reads only groups that hold a share on something of its own plugin in its tenant, and gets `Denied` for every other, whether it exists or not. The guide says that such a list serves to tell people and is not shown.
- Who is switched off, and teams, are left out as in `find`.
- In a test, a person reads a group they are in, or after `stand_ins().make_administrator("1")` all of them.

## Who left

Nothing is cached: who left is missing in the next answer. An app that keeps the people itself listens to the new `platform::GROUP_CHANGED` (`group.changed`) and reads the group again. `group.removed` stays as it is.

- It comes when somebody joins or leaves, is removed, or is switched off or on. Several changes that wait together arrive once. It names the group, not the person.
- Triggers in the database send it (migration `1230_group_changes.sql`), so it does not matter whether the admin page, an import, an invitation or single sign-on made the change.
- `set_members` and `set_for_user` used to delete and write everybody anew. They now write only the difference, or every save would announce a change.

## Run

- a.cloud: the tests of `acloud-core` and `acloud-platform` on a real PostgreSQL, 44 server tests about groups, users, single sign-on and team folders (these before the change of who may ask), `cargo fmt`, clippy without warnings on both libraries, `cargo xtask verify` 17 of 17.
- The new tests are red when the check for jobs or the one for persons is taken out, and when the old `set_members` comes back.
- SDK: the tests of the workspace, `cargo fmt`, clippy on libraries and programs, also for wasm32.
- 10,001 people in one group: 51 pages in 256 ms, a page 2 ms in the middle and 19 ms at most. Saving that group with one person less: 26 ms.

## Red here, not from this patch

- `memory::a_huge_value_is_refused_before_this_process_holds_it` is red without the patch too (SQLSTATE 42601 here on PostgreSQL 16).
- `walls::without_the_parser_a_login_reaches_nothing_outside_its_schema` is red without the patch too (22023 instead of 42501, PostgreSQL 16).
- SDK `a_cluster_keeps_its_rows_and_stops_when_dropped`: it starts a PostgreSQL of its own, which did not start here.
- clippy with all targets stops at an `unwrap` in `crates/platform/tests/suite/people.rs` and one in `crates/acloud/tests/services.rs` of the SDK, both older than the patch.

## Not run

- The other 338 server tests, 17 that need further services, and the browser tests.

## The wiki's half

`wiki/0001-….patch` lets the wiki share a page with a group. It applies to `app/wiki` at 7eb52cc6 and joins once a named pair holds `members`; nothing in it needs a migration.

- With both patches on the pair of 0.93.1 (they apply to 335dd949 and 8abe0cfa without a conflict): 40 and 196 tests of the wiki, its page tests and `xtask verify` are green.
- On a running a.cloud with this patch, before 0.93.1: Ada, who is not in the group, shared a page, and both members were told once. Ada saw the name of the group and no list. A group of 10,002 people was told within about two seconds, the request itself took 117 to 128 ms.
