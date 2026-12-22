# Go

Plugins that may start: wiki, projects

## What is ready

- SDK: `https://github.com/a-cloud-dev/sdk`, branch `main` (32ad86d or later). Clone it beside this repository, `cargo install --path crates/acloud-cli --locked`, then `npm install --no-package-lock --prefix ui`. Start with `guide/README.md`.
- Server: `https://github.com/a-cloud-dev/a.cloud`, branch `main` (2e56acc4 or later). `acloud test` needs only a PostgreSQL 17. For `acloud dev` give it a program: build it once with `cargo build --package acloud --package acloud-render --package acloud-extract` (see `deploy/Dockerfile` for what the web part needs) and set `ACLOUD_BINARY`. The container image `ghcr.io/a-cloud-dev/a.cloud:0.6.0` is being published; use it if you can pull it.
- Platform interfaces today: sql, blobs, events, jobs, schedules, search, access, directory, notifications, live, caller, page uploads. Not yet: files, http-client, secrets, render.

## News

- 2026-12-23: SDK main is 477459a: the file field empties after sending, better examples. Coming next to `@a-cloud/ui`: files in list rows, Table, Callout, NameField, InlineConfirm, SplitAction, SegmentedControl, FilterChip, PersonPicker, Crumbs, CopyField. Plan with them, do not rebuild them. The reworked look arrives by itself.
- 2026-12-23: the reworked UI library and the new icons are on a.cloud main (51625fd6). Build your server from that state or later, so that your pictures show the new look. `docs/ui.md` and `docs/ui-components.md` there describe it, above all "As few popups as possible".
- Limits: 1 GiB of stored data per plugin, 5000 rows and 512 KiB per query, 256 KiB per request body, 4 MiB for the page bundle.

## Order of work

Push small commits to `app/<id>` often, at least once per finished stage, with an updated `SCORECARD.md`. First a complete, usable core of the product (all main screens connected), then depth. Do not open pull requests; the lead session reads the branch, reviews and merges.
