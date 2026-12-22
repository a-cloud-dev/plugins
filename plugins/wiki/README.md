# Wiki

Spaces, a tree of pages, versions, comments and restrictions, as a plugin for a.cloud.

- `src/` handlers and data model. `access.rs` decides what a person may see; every query for pages goes through its `visible!` and `may_see!`.
- `page/` the user interface, only with elements of `@a-cloud/ui`. `shared/reading.ts` prepares a text for reading, `shared/draft.ts` keeps the draft.
- `page/texts/` English and German. `page/texts.test.ts` fails when a text is missing in one language.
- `tests/` the plugin against a real PostgreSQL.
- `SCORECARD.md` what works compared with Confluence, with proof. `CORE-REQUESTS.md` what the platform has to offer first.

```bash
acloud-plugin check
```

```bash
DATABASE_URL=postgres://postgres@127.0.0.1:5432/postgres acloud-plugin test
```

```bash
acloud-plugin dev
```
