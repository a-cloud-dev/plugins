# Wiki

Spaces, a tree of pages, versions, comments and restrictions, as a plugin for a.cloud.

- `src/` handlers and data model. `access.rs` decides what a person may see; every query for pages goes through its `visible!` and `may_see!`.
- `page/` the user interface, only with elements of `@a-cloud/ui`. `shared/reading.ts` prepares a text for reading, `shared/draft.ts` keeps the draft of a new page, `shared/together.ts` the draft everybody writes in.
- `page/texts/` English and German. `page/texts.test.ts` fails when a text is missing in one language.
- `tests/` the plugin against a real PostgreSQL, one program: `suite.rs` names every file.
- `SCORECARD.md` what works compared with Confluence, with proof. `CORE-REQUESTS.md` what the platform has to offer first.

```bash
acloud-plugin check
```

```bash
DATABASE_URL=postgres://postgres@127.0.0.1:5432/postgres acloud-plugin test
```

```bash
cargo clippy --all-targets
```

The rules of a.cloud, from the top of this repository:

```bash
cargo run -q --manifest-path ../a.cloud/Cargo.toml -p xtask -- verify --rules plugin --root plugins/wiki
```

```bash
acloud-plugin dev
```
