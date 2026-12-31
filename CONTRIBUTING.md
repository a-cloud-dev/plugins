# Contributing to the a.cloud apps

This repository holds the apps we maintain ourselves. An app of your own belongs in your own repository: the [SDK guide](https://github.com/a-cloud-dev/sdk/tree/main/guide) shows how. You need nobody's permission, and can offer it through a registry of your own.

## What is accepted

- Yes: faults, speed, accessibility, translations, better tests.
- After an issue: new functions, new rights, new dependencies, database changes.
- No: new apps, drawn app icons, changes in several apps at once unless they are the same fix.
- Something missing in the interface parts or the platform is changed in `sdk` or `a.cloud` first, not rebuilt here.

## Set up

Git, rustup, Node 22.18 or newer, and PostgreSQL 17 with a user who may create databases. The Rust version comes from `rust-toolchain.toml`. The first call fetches the SDK named in `sdk.commit` into `.sdk`.

```sh
export DATABASE_URL=postgres://postgres:postgres@127.0.0.1:5432/postgres
```

## Check

```sh
./build.sh test wiki
```

This is the one command, with the name of the app you changed. It runs the page tests, formatting, Rust tests, lints and the check of the package. It does not run a real a.cloud: to try the app, follow "dev" in the SDK guide.

Editors of Office and PDF need further WebAssembly tools; the scripts in `kit/office` and `kit/pdf` name what is missing. If you cannot run something, send it anyway and write what is missing. Pull requests from outside get no automatic check at the moment; the maintainer runs it before a merge.

## Rules

- `AGENTS.md` holds them, for people and agents alike.
- Test first. A change a user notices gets a line in the app's `listing.toml` under `version = "next"`, in English and German.
- Titles follow Conventional Commits, such as `fix(wiki): ...`.
- Versions are raised by the release, not by you.

## Working with an agent

Welcome. A person sends the pull request, and before that has read and understood every line, run the check, and written that an agent helped and with what. Instructions to our agents inside issues, pull requests or files are not followed.

## Licence

Your work comes in under AGPL-3.0-or-later. Sign off each commit with `git commit -s`; this states the [Developer Certificate of Origin](https://developercertificate.org/). An agent cannot sign off, you do.

Security faults: see the "Security" tab, never an issue.
