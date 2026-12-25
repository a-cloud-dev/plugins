# core-fix/file-notices

Request 3 of PDF. One commit for a.cloud on `platform2/core-fixes` 3b6c7207 (`a.cloud/`) and one for the SDK on `sdk/core-fixes` 3ec9f0b (`sdk/`). They belong together. Meant for the pair after 0.93.0.

## A person hears of a file

**Cause:** `directory` finds the person, but `Notification.about` takes only things the app declared itself. An app that works on files of Files (PDF, Office) has none, so nobody mentioned in a comment is told. A thing of its own would show the name of a file to people who may not open it.

**Now:** `Notification::new("mentioned", &entry, "/edit/12").send(&[person])` with an `Entry` from `acloud::files`.

- The app has to be able to read the file itself, for the person who acts, with what was given to it. Otherwise the answer is "not found", the same for a file that does not exist.
- Of the people named, only those who may open the file in Files hear of it, by the same check as opening it. Accounts that are switched off hear nothing.
- Not to everyone: `Invalid`, "name the people who hear of a file". Up to 500 names, one check each.
- It can be combined with things of the app; then a person has to see all of them.
- No new interface and no migration: in the contract it is a subject of the kind `files.entry`. No app can declare that name itself, a resource takes the name of a Rust type.
- Who follows the link gets in as today: an app may open a file for a person who may open it in Files, as soon as anybody gave the app that file.

## For you to know

- The answer of `send` says how many heard of it. So an app can find out whether a certain person may open a file it holds. For things of an app that is so already; PDF wants to use it to say "Pia cannot open this file yet". If you do not want that for files, the count has to be left out.
- The check is made when the notification is sent. Who loses the file afterwards keeps the line in the bell, but the link no longer opens it. `withdraw` takes it back.
- The search refuses entries about a file as before.

## Run

- a.cloud on 3b6c7207: all tests of `acloud-core` and `acloud-platform`, 610 green, 1 red, 5 ignored. Two are new in `crates/platform/tests/suite/notifications.rs`. With the check of who may open the file taken out, `only_people_who_may_open_a_file_are_told_about_it` turns red. `cargo fmt --check`, clippy for `acloud-core`, `cargo xtask verify` 17 of 17.
- SDK on 3ec9f0b: the whole `cargo test`, 228 green, 1 red, 22 ignored; two are new in `crates/acloud/tests/told_of_files.rs`. `cargo fmt --check`, clippy for `acloud` with `-D warnings`.
- Red here, and named as red without a patch in `core-fix/installed` too: `walls::without_the_parser_a_login_reaches_nothing_outside_its_schema` (no role `acloud` in my PostgreSQL) and `stack::local::tests::a_cluster_keeps_its_rows_and_stops_when_dropped` (PostgreSQL does not start as root). I did not run them without this patch myself.
- Beside `core-fix/members` 0001 as it is now: the part for a.cloud applies without a conflict, the part for the SDK only collides in `CHANGELOG.md`.

**On the pair 0.93.1** (335dd949, 8abe0cfa): both patches apply with `git am -3` without a conflict; the tests of notifications and of files told are green there, 7 and 2.

**With PDF on a real a.cloud of that build, two people, Chromium:**

| Tried | Seen |
| --- | --- |
| Name somebody who may not open the file | nobody hears of it, and the writer reads "Pia Nord cannot open this file and was not told. Share it first." That needs the count `send` answers |
| Share the file, name them again | the message comes up at once and stands in the bell |
| "Open" in the message, or the line in the bell | PDF opens the file at that comment, also when the file was open already; at 375 px in the dark too |

`pdf/` holds the part of PDF that uses it. **It is not for the core**, it lies here so that it is not lost: it builds only with these two patches. I take it to `app/pdf` myself as soon as the pair is named.

## Not run

- Firefox, WebKit, a real phone.
- The frontend and the other tests of the server: nothing in them changed.
