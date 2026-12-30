# Apps for a.cloud

The apps of [a.cloud](https://github.com/a-cloud-dev/a.cloud). They are installed from the server's app store.

## The apps

| App | Folder | What it is for |
| --- | --- | --- |
| [Calendar](plugins/calendar/README.md) | `plugins/calendar` | Events, shared calendars and invitations |
| [Chat](plugins/chat/README.md) | `plugins/chat` | Messages, teams, meetings and calls |
| [Contacts](plugins/contacts/README.md) | `plugins/contacts` | People and address books |
| [Documents](plugins/documents/README.md) | `plugins/documents` | Every document found by the words in it, scans, pictures and Office files too |
| [Forms](plugins/forms/README.md) | `plugins/forms` | Forms, registrations, requests and quizzes |
| [LaTeX](plugins/latex/README.md) | `plugins/latex` | Writing LaTeX together, with the finished page beside it |
| [Mail](plugins/mail/README.md) | `plugins/mail` | Your own mail server and mailbox |
| [Office](plugins/office/README.md) | `plugins/office` | Documents, spreadsheets and presentations |
| [Org chart](plugins/orgchart/README.md) | `plugins/orgchart` | Who does what, and who leads whom |
| [PDF](plugins/pdf/README.md) | `plugins/pdf` | Reading and changing PDF files |
| [Photos](plugins/photos/README.md) | `plugins/photos` | All your photos and videos on one timeline, with albums, a map and people |
| [Projects](plugins/projects/README.md) | `plugins/projects` | Issues, boards and releases |
| [Whiteboard](plugins/whiteboard/README.md) | `plugins/whiteboard` | Drawing and thinking together on one board |
| [Wiki](plugins/wiki/README.md) | `plugins/wiki` | Pages written together |

`kit/shared` holds what Office and PDF share. `kit/office` and `kit/pdf` hold the engines of Office and PDF. Their built files are kept in the app folders, so building an app does not build them. After a change to an engine, run `kit/office/build.sh` or `kit/pdf/build.sh`.

## Build

You need git, [rustup](https://rustup.rs) and Node 22.18 or newer. The Rust version is read from `rust-toolchain.toml`.

One app:

```bash
./build.sh mail
```

All apps:

```bash
./build.sh all
```

The first run fetches the SDK from [a-cloud-dev/sdk](https://github.com/a-cloud-dev/sdk) into `.sdk`, at the commit named in `sdk.commit`. To move to a newer SDK, change that file.

Each app is packaged and signed with your key. `.sdk/target/debug/acloud-plugin keys` shows it and creates one if you have none.

## Test

The tests need a PostgreSQL server. They create and remove their own databases.

```bash
export DATABASE_URL=postgres://user@127.0.0.1:5432/postgres
./build.sh test mail
./build.sh test all
```

A test run covers the page tests, formatting, the Rust tests, clippy and the check the app store makes.

## Releases

Every app has its own version and its own release, tagged like `mail-v1.2.3`. [release-please](https://github.com/googleapis/release-please) reads the commit messages (`fix: ...`, `feat: ...`) and keeps one pull request open with the next versions and changelogs. Merging it makes the releases, and each gets its package, unsigned. A package that is attached is never replaced. The [registry](https://github.com/a-cloud-dev/registry) signs it after a review, and only then does the store offer it.

What the app store says about a new version is written by hand in the app's `listing.toml`, together with the change. Add one block above the others, or a line to the block that is already waiting:

```toml
[[changelog]]
version = "next"
date = "2026-01-31"

[changelog.entries]
en = ["The search finds tasks too."]
de = ["Die Suche findet auch Aufgaben."]
```

The release pull request puts the version and the day in. A release without such a block says "Small fixes and improvements."

A change outside `plugins/`, such as in `kit/` or `sdk.commit`, releases nothing by itself: commit it together with the apps it changes.

## Shared by all apps

| File | What it decides |
| --- | --- |
| `sdk.commit` | The SDK every app is built with |
| `rust-toolchain.toml` | The Rust version |
| `clippy.toml` | Lint limits |
| `deny.toml` | Which licences and sources `cargo deny check` accepts in the kits |
| `tsconfig.app.json` | TypeScript settings of the pages |
| `build.sh` | How apps are built and tested |

## Earlier plugins

Plugins in the format of a.cloud before 0.7 are kept in the branch `originals`.
