# Forms

Ask questions and read the answers, as a plugin for a.cloud: forms, registrations, orders, requests with approval and quizzes.

- `src/` handlers and data model. `rights.rs` decides who may see and change a form, `visitor.rs` alone decides who may answer. `sending.rs` takes an answer: door, places and limits are counted in the same transaction. `results/` adds up, exports and keeps the table in Files.
- `page/` the user interface, only with elements of `@a-cloud/ui`. `ask/` draws the form for those who answer and for the preview, `edit/` is the desk of the maker.
- `src/designs/` the pictures of the ready designs.
- `page/texts/` English and German. `page/texts.test.ts` fails when a text is missing in one language.
- `tests/` the plugin against a real PostgreSQL, one program: `suite.rs` names every file.

A form without names keeps no person, no time and no file name with an answer, and shows and exports the answers in a mixed order and in groups of five (`hiding.rs`).

```bash
acloud-plugin check
```

```bash
DATABASE_URL=postgres://postgres@127.0.0.1:5432/postgres acloud-plugin test
```

```bash
cargo clippy --all-targets
```

Everything at once, from the top of this repository:

```bash
./build.sh test forms
```
