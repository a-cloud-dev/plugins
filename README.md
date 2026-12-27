# Apps for a.cloud

The apps of [a.cloud](https://github.com/a-cloud-dev/a.cloud). They are installed from the server's app store.

## The apps

| App | Folder | What it is for |
| --- | --- | --- |
| [Calendar](plugins/calendar/README.md) | `plugins/calendar` | Events, shared calendars and invitations |
| [Chat](plugins/chat/README.md) | `plugins/chat` | Messages, teams, meetings and calls |
| [Contacts](plugins/contacts/README.md) | `plugins/contacts` | People and address books |
| [Mail](plugins/mail/README.md) | `plugins/mail` | Your own mail server and mailbox |
| [Office](plugins/office/README.md) | `plugins/office` | Documents, spreadsheets and presentations |
| [PDF](plugins/pdf/README.md) | `plugins/pdf` | Reading and changing PDF files |
| [Projects](plugins/projects/README.md) | `plugins/projects` | Issues, boards and releases |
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

`plugins/diagrams`, `references`, `tex`, `markdown-pro`, `forms`, `github-projects` and `paperless-ngx` are written for the plugin format of a.cloud before 0.7. They are built with the tools in `tools/`, `packages/` and `crates/`, set up by `package.json` and `Cargo.toml` at the root. The plugins these eight apps replaced are kept in the branch `originals`.
