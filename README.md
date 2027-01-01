<h1 align="center">Apps for a.cloud</h1>

<p align="center">
  <strong>The apps we maintain ourselves.</strong><br>
  An administrator installs them from the App Store of <a href="https://github.com/a-cloud-dev/a.cloud">a.cloud</a>.
</p>

<p align="center">
  <a href="#in-the-app-store">Apps</a> &nbsp; · &nbsp;
  <a href="#build">Build</a> &nbsp; · &nbsp;
  <a href="https://github.com/a-cloud-dev/sdk/blob/main/guide/README.md">Write your own</a> &nbsp; · &nbsp;
  <a href="CONTRIBUTING.md">Take part</a>
</p>

Every app runs in a sandbox and gets only the rights an administrator allows. Ours use the same [SDK](https://github.com/a-cloud-dev/sdk) and the same rights as an app by anybody else.

## In the App Store

| | App | What it is for |
| --- | --- | --- |
| <img src="plugins/calendar/assets/icon.svg" alt="" width="32" height="32"> | [Calendar](plugins/calendar/README.md) | Plan days and weeks, invite people and share calendars. |
| <img src="plugins/chat/assets/icon.svg" alt="" width="32" height="32"> | [Chat](plugins/chat/README.md) | Chats, teams and meetings in one place. |
| <img src="plugins/contacts/assets/icon.svg" alt="" width="32" height="32"> | [Contacts](plugins/contacts/README.md) | Everyone you know in one place, on every device. |
| <img src="plugins/mail/assets/icon.svg" alt="" width="32" height="32"> | [Mail](plugins/mail/README.md) | Your mail, quick to read and quick to answer. |
| <img src="plugins/office/assets/icon.svg" alt="" width="32" height="32"> | [Office](plugins/office/README.md) | Documents, spreadsheets and presentations next to your files. |
| <img src="plugins/pdf/assets/icon.svg" alt="" width="32" height="32"> | [PDF](plugins/pdf/README.md) | Read, edit, comment, sign, redact and arrange PDF files. |
| <img src="plugins/projects/assets/icon.svg" alt="" width="32" height="32"> | [Projects](plugins/projects/README.md) | Plan work with issues, boards, sprints and reports. |
| <img src="plugins/wiki/assets/icon.svg" alt="" width="32" height="32"> | [Wiki](plugins/wiki/README.md) | Write down what your team knows, and find it again. |

## Coming

Not in the App Store yet, and without a date.

| | App | What it is for |
| --- | --- | --- |
| <img src="plugins/latex/assets/icon.svg" alt="" width="32" height="32"> | [LaTeX](plugins/latex/README.md) | Write LaTeX together and see the finished page beside it. |
| <img src="plugins/whiteboard/assets/icon.svg" alt="" width="32" height="32"> | [Whiteboard](plugins/whiteboard/README.md) | Draw and plan together on one large sheet. |
| <img src="plugins/documents/assets/icon.svg" alt="" width="32" height="32"> | [Documents](plugins/documents/README.md) | Find scanned paper and other documents by the words in them. |
| <img src="plugins/orgchart/assets/icon.svg" alt="" width="32" height="32"> | [Org chart](plugins/orgchart/README.md) | Departments, teams and roles. |
| <img src="plugins/forms/assets/icon.svg" alt="" width="32" height="32"> | [Forms](plugins/forms/README.md) | Ask questions and collect the answers. |
| <img src="plugins/photos/assets/icon.svg" alt="" width="32" height="32"> | [Photos](plugins/photos/README.md) | Pictures from your files, by day and by place. |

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

`kit` holds what several apps share: `kit/shared` is for Office and PDF, `kit/office` and `kit/pdf` are their engines. Their built files are kept in the folders of the apps, so building an app does not build them. After a change to an engine run `kit/office/build.sh` or `kit/pdf/build.sh`.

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

## Take part

Faults and ideas go into the [issues](https://github.com/a-cloud-dev/plugins/issues), security faults into a [private report](https://github.com/a-cloud-dev/plugins/security/advisories/new). How to change an app is in [`CONTRIBUTING.md`](CONTRIBUTING.md), the rules are in [`AGENTS.md`](AGENTS.md).

## Licence

[AGPL-3.0-or-later](LICENSE). Plugins in the format of a.cloud before 0.7 are kept in the branch `originals`.
