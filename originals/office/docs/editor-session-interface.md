# Editor session interface

The browser build of `crates/editor/wasm` exports one class and one function. Everything is JSON text in and out except pixels and file bytes. Source: `crates/editor/wasm/src/lib.rs`, TypeScript wrapper: `server/resources/js/ui/editor/engine/session.ts`.

```ts
class Session {
  static open(kind: 'document' | 'presentation' | 'spreadsheet' | 'pdf', name: string, bytes: Uint8Array): Session  // throws a string on a bad file
  run(id: string, params: string): string        // params is JSON, returns Outcome JSON, throws on refusal or failure
  commands(): string                             // CommandDescriptor[] JSON
  view(query: string): string                    // ViewInfo JSON, query is JSON (document: {})
  tile(query: string): Tile                      // pixels
  state(): string                                // EngineState JSON
  save(format: string): Uint8Array               // 'docx' for documents
  undo(): string                                 // Outcome JSON
  redo(): string                                 // Outcome JSON
  free(): void
}
function addFont(bytes: Uint8Array): number      // TTF/OTF/TTC, returns the number of faces added; call before open
class Tile { width: number; height: number; rgba: Uint8Array }  // straight RGBA, row-major
```

## JSON shapes

```ts
type Outcome = {
  result: unknown            // the engine's own result (document: the selection after the command)
  revision: number           // grows by one for every run that changed the document
  changed: boolean           // the document content or formatting changed
  selectionChanged: boolean
  dirty: boolean
  canUndo: boolean
  canRedo: boolean
  dirtyFromPage: number | null   // additive: first page (0-based) that may have changed, null when the document did not change; pages before it keep their pixels
}

type CommandDescriptor = {
  id: string                 // registry id, e.g. 'format.bold', 'text.insert', 'caret.set'
  label: string
  location: string           // 'Home › Font': tab and group, used to generate menus
  shortcut: string           // portable notation, 'Mod+B', alternatives separated by ' / '
  params: string             // human description of the JSON params
  enabled: boolean
  disabledReason: string | null
  replayable: boolean        // changes the document: becomes a collaboration operation
  localOnly: boolean         // caret, selection, view: never leaves the client
  collab: 'anchored' | 'exclusive' | 'local'   // additive, see below
}

type ViewInfo = {
  revision: number
  pages: { w: number; h: number; number: number }[]       // points
  caret: { page: number; x: number; top: number; height: number; width: number } | null   // 0-based page, points
  selection: { page: number; x: number; y: number; w: number; h: number }[]
  layoutMs: number
}

type TileQuery = { page: number; x: number; y: number; w: number; h: number; scale: number }  // points; scale = pixels per point, 0.25 to 4

type EngineState = {
  kind: 'document'; title: string; revision: number; dirty: boolean
  canUndo: boolean; canRedo: boolean; undoDepth: number
  words: number; selectedText: string
}
```

## Commands the page uses

| Purpose | Command | Params |
| --- | --- | --- |
| Click or drag | `caret.set` | `{ page, x, y, extend? }` page 0-based, x and y in points |
| Typing and IME commit | `text.insert` | `{ text }` |
| Enter, Backspace | `text.newParagraph`, `text.backspace` | `{}` |
| Arrows, Home, End | `caret.left`, `caret.right`, `caret.up`, `caret.down`, `caret.home`, `caret.end`, ... | `{ extend? }` |
| Formatting | `format.bold`, `format.italic`, `format.underline`, `para.alignLeft`, ... | `{}` |
| Select all | `select.all` | `{}` |
| History | `edit.undo`, `edit.redo` (or `undo()`, `redo()`) | `{}` |

## Refusals

`run` refuses ids starting with `file.`, `macro.`, `automate.`, `app.`, `window.`, `python.`, `options.`, `packs.`, params named `path`, `url`, `uri`, `command`, `script`, `program`, and params over 16 MiB. These ids are also left out of `commands()`. `open` refuses files over 96 MiB. `tile` clamps its rectangle to 4000 points and the scale to 0.25 to 4.

## Additions for collaboration (additive)

```ts
class Session {
  runRemote(id: string, params: string): string   // like run, for a command that came from another client
  setHistoryMode(mode: 'coalesce' | 'perRun'): void
}
```

- `setHistoryMode('perRun')`: every `run` pushes exactly one undo entry. Typing no longer joins across calls (the host closes the typing group before each command). `'coalesce'` (the default) keeps normal typing undo. Collaboration uses `perRun`, which makes `historyDepth()` grow by one per applied local command, as `features/collab` `EngineHost` requires.
- `runRemote`: applies the command, then clears the local undo and redo stacks and reports `canUndo: false`, `canRedo: false`. Snapshots in the engine's history do not contain the remote change, so undoing through one would undo someone else's edit. The policy is therefore: Undo reaches back to the last remote operation, and the rebaser's own undo of pending commands happens before the remote run. No engine patch is needed (`Session::reset_history` is public).

## Anchored operations (additive)

```ts
class Session {
  setAuthor(author: string): void                      // names the local user; remote operations by others map the local caret
  anchoredParams(params: string): string               // params JSON with the author's selection in "@at"; submit this to the sequencer
  applyCommitted(op: string): string                   // op = { seq, baseSeq, author, command, params } JSON; returns Outcome JSON
}
```

The `op` stream event supplies the fields: `seq`, `baseSeq`, `command`, `params`, and `author = connection` (the connection id of the editing instance, never the user id); set the local author with `setAuthor(connection)` from Hello's `you.connection`, and again after every reconnect, before `applyPending` or `applyCommitted` of the client's own operations.

`applyCommitted` is for operations in log order, from other authors and, once acknowledged, from the local author. It reads and removes `@at`, maps it through the effects of the operations with `baseSeq < seq' < seq` by other authors, sets the selection, runs the command, records the effect, and maps the local caret when the author is somebody else. See section 10 of `docs/editing-architecture.md` for the mapping rules, tests and limits. `run` stays the call for local, unsent edits and for the keyboard.

The worker has the same three methods: `setAuthor { author }`, `anchoredParams { params }` (result is the params object) and `applyCommitted { op }` (result is `Outcome`); `recover` replays committed operations through `applyCommitted`.

## Collaboration class of a command (additive)

`CommandDescriptor.collab` says what a command may do in a collaborative session. It is computed from the registry and the current selection (`crates/editor/host/src/classify.rs`) and recomputed with `commands()`, so it can change after a caret move.

| `collab` | Meaning | What the page does |
| --- | --- | --- |
| `anchored` | An edit that carries the author's selection (`anchoredParams`) and replays with position mapping. | Submit it as an operation; apply others with `applyCommitted`. |
| `exclusive` | An edit that cannot be mapped (column insert and delete, block moves, sort, merge and split, conversions, drawing objects, page layout, styles, references, anything outside the body story). | Take the document lock (`POST /editing/{id}/lock?connection=`), run and submit the operation, release (`DELETE`). Everybody else gets 423 `locked` on submit and retries. The lock lasts 10 seconds, is extended by the owner's operations, and is released when the connection leaves. |
| `local` | Never logged: caret and selection, view, options, proofing, read aloud, undo and redo of the engine (collaboration uses selective undo), clipboard reads (the page converts a paste into explicit insert operations), date, time, author and comment commands. | Run locally. A `local` command with `replayable: true` changes the document only on this client, so the page disables it in a collaborative session (or converts it). |

The classification of every command is the table `docs/editor-collab-classes.tsv` (id, class, whether it edits). A test fails when a command is added, removed or reclassified without the table being regenerated (`UPDATE_COLLAB_TABLE=1 cargo test --test document every_command`), so a new command always gets a decision. Counts today: 214 anchored, 190 exclusive, 250 local (20 of them edit the document and must be disabled or converted).

## Autocorrect (additive)

`Session.setAutocorrect(on: boolean)` switches the engine's AutoCorrect and AutoFormat As You Type (one master switch: two initial capitals, sentence capitals, replacements, smart quotes, fractions, ordinals, dashes, links, automatic lists, border lines, heading styles). `applyCommitted` and `runRemote` always run with it off and restore the setting; the checkpoint child replays with it off. A collaborative page must call `setAutocorrect(false)` before it submits the first operation, because an operation is replayed as written: with it on the author's own document would differ from every replica (`QP` typed locally becomes `Qp`, the log says `QP`). The worker has `setAutocorrect { on }`.

## Optimistic local operations (additive)

```
Session.applyPending(op: string): string   // op = { baseSeq, author, command, params } JSON; returns Outcome JSON
Session.rewindPending(): string            // returns Outcome JSON
```

`applyPending` runs a local, not yet acknowledged operation so the author sees it at once. `params` carry `@at` from `anchoredParams`. The first pending operation snapshots the document and the selection. The operation is mapped through the committed effects of other authors with `seq > baseSeq`, run with autocorrect off, and its effect is not recorded in the committed frame.

`rewindPending` restores the snapshot, clears the pending state and clears undo and redo (as `runRemote` does). `Outcome.dirtyFromPage` is the first page that differs, or `0` when a pending command was not a local edit. With nothing pending it returns `changed: false` and `dirtyFromPage: null`.

The client rule for every committed operation, including the author's own acknowledgement: `rewindPending`, then `applyCommitted(op)`, then `applyPending` for each operation still unacknowledged, in send order. The worker has `applyPending { op }` and `rewindPending`; `recover` replays pending operations last.

## Worker protocol

`generated/editor/document/worker.js` (source: `crates/editor/wasm/worker.js`, `worker-handler.js`) runs the module in a Web Worker. The page creates `new Worker(url, { type: 'module' })` and talks in request and response messages. `createHandler(glue)` in `worker-handler.js` is the same code without the `self` wiring, so it is tested in Node.

Request: `{ id: number, method: string, args?: object }`. Response: `{ id, ok: true, result }` or `{ id, ok: false, error: string, trapped: boolean }`. One response per request, in any order; the page matches by `id`.

| method | args | result |
| --- | --- | --- |
| `init` | `{ module: URL string or bytes of the .wasm, fontFiles?: Uint8Array[] }` | `null`; call once before `open` |
| `open` | `{ kind, name, bytes: Uint8Array }` | `null`; the worker keeps `bytes` and the log for `recover` |
| `run` | `{ command, params, origin?: 'local' or 'remote' }` | `Outcome` |
| `undo`, `redo`, `commands`, `state` | none | `Outcome`, `Outcome`, `CommandDescriptor[]`, `EngineState` |
| `view` | `{ query?: object }` | `ViewInfo` |
| `tile` | `{ query: TileQuery }` | `{ width, height, rgba: Uint8Array }`; `rgba.buffer` is transferred (list it in `postMessage`'s transfer list) |
| `save` | `{ format }` | `Uint8Array`; its buffer is transferred |
| `setHistoryMode` | `{ mode }` | `null` |
| `recover` | none | `{ replayed: number }` |

Errors: a thrown engine error (refused command, bad file) gives `ok: false, trapped: false` and leaves the session usable. A wasm trap (`WebAssembly.RuntimeError`, which is what a Rust panic becomes, because wasm cannot unwind) gives `trapped: true`; the worker then answers every request except `recover` and `init` with `trapped: true`. `recover` boots a fresh module instance, reopens the original bytes and replays every command of the log that changed the document, in order, then answers; the command that trapped is not in the log (only successful runs that changed the document are). The page should show a notice, call `recover`, and re-request `view`.

## Contract with `features/collab` (`EngineHost`)

`EngineSession` (the TypeScript wrapper) has `run(command, params, origin?) => boolean`, `undo()`, `redo()` and `historyDepth()`. Two engine behaviours break the rebaser's assumptions and need an upstream change in `wordcraft-engine` (`Session` keeps its history private):

1. Consecutive `text.insert` calls join into one undo step (`undoDepth` grows once for five letters), so "one local run pushes exactly one history entry" does not hold. A switch that ends the typing run before every command is needed.
2. A remote-origin run must not enter the user's undo history; the engine has no such mode.

## Adding an engine adapter (extension points)

One kind of file is one adapter. Everything below is in `crates/editor` unless said otherwise.

1. **Dependency and feature.** Add the engine as a git dependency in `crates/editor/Cargo.toml` (`[workspace.dependencies]`, one rev per repo; the craft-libs `[patch]` block there is the one revision all engines share) and as an optional dependency of `host/Cargo.toml` with a feature named after the kind (`document` is the model: `document = ["dep:wordcraft-engine", ...]`). Add the same feature to `wasm/Cargo.toml` (`document = ["acloud-editor/document"]`) and to `child/Cargo.toml` if the child should support it. Never put two engines in one wasm build: each build enables exactly one kind feature.
2. **Kind.** `host/src/kind.rs`: `Kind` already has `Document`, `Presentation`, `Spreadsheet`, `Pdf` and `Kind::parse` (tags `document`, `presentation`, `spreadsheet`, `pdf`). Add the match arm in `open()` behind `#[cfg(feature = "...")]`, returning `Box<dyn Editor>`.
3. **Adapter.** `host/src/<kind>.rs`: a struct that implements `Editor` (`host/src/host.rs`). Required: `kind`, `run`, `commands`, `view`, `tile`, `state`, `save`, `revision`, `undo`, `redo`, `run_remote`, `set_per_run_history`. Optional with defaults: `set_author`, `set_autocorrect`, `anchored_params`, `apply_committed` (return `Unsupported` until the kind has anchored operations). `CommandDescriptor.collab` is computed by `classify::collab_class`; give a new kind its own rule table or classify everything `exclusive` until it has anchoring. `view` and `tile` are free-form per kind (a window of cells, a slide, a page); document the shapes in this file. Reuse `policy::refusal` for the browser host policy and `merge::merge_package` for packages (it is OPC generic: DOCX, XLSX and PPTX all work).
4. **Tests.** Copy the pattern of `host/tests/document.rs` (corpus round trip over `crates/office/tests/corpus/<kind>`, deterministic replay, refusal, hostile bytes) and `host/tests/collab.rs` (convergence). A classification table `docs/editor-collab-classes-<kind>.tsv` plus the table-matches-registry test keeps new commands reviewed.
5. **wasm module name.** `wasm/build.sh` builds with the default feature set and writes `<out>/document/`. For another kind pass the feature (`cargo build ... -p acloud-editor-wasm --no-default-features --features presentation`) and write `<out>/<kind>/`; the glue file names stay `acloud_editor_wasm*.js/.wasm`, so the page loads `@/generated/editor/<kind>/acloud_editor_wasm.js` and its `?url` wasm. `worker.js` and `worker-handler.js` are kind independent. `ui/editor/engine/loader.ts` currently imports the `document` module: a new kind adds its own import there (the vite stub in `server/scripts/engineStub.ts` already covers any path under `generated/editor/`). Size budget and lazy loading are per kind: load the module only when an editor of that kind opens.
6. **Child.** `child/src/main.rs`: `checkpoint <kind>`, `convert <kind> <format>` and `probe <kind>` already dispatch on `Kind`; add the kind's save format to `checkpoint` (it is `docx` for documents) and the format to `convert`. The server side (`crates/office/src/editor_child.rs`, `server/src/http/handlers/editing_replay.rs`) calls `checkpoint document` today; generalise the kind argument and the `OfficeKind` check when the child supports another kind.
7. **What not to change without telling the parent:** the `Session` method names and JSON shapes in this file, `worker-handler.js` method names, `Editor` trait methods that exist, `CommittedOp` (`acloud_editor_protocol::Op`) and the child's stdin framing.

## PDF kind (additive)

`Session.open('pdf', name, bytes)` runs pdfcraft. `view({})` returns the common `ViewInfo` fields (`pages` in points after `/Rotate`, `selection` as view-space boxes, `caret: null`) plus:

```ts
type PdfView = {
  matches: { page: number; x: number; y: number; w: number; h: number; current: boolean }[]
  matchCount: number; matchIndex: number; matchPage: number | null
  selectedText: string; selectedPages: number[]
  fields: { name: string; kind: 'text' | 'checkbox' | 'radio' | 'button' | 'combo' | 'list' | 'signature'; value: string[]; options: [string, string][]; multiline: boolean; readOnly: boolean; maxLen: number | null; tooltip: string | null; widgets: { page: number; x: number; y: number; w: number; h: number; on: string | null }[] }[]
  annotations: { page: number; index: number; subtype: string; author: string | null; contents: string | null; x: number; y: number; w: number; h: number }[]
  redactionMarks: number
}
```

All coordinates in commands are view-space points (origin top left, y down) of the 0-based `page`. `tile({ page, x, y, w, h, scale })` renders the page with its comments and form appearances. `save('pdf')` writes the engine's incremental update: the original bytes plus one appended revision (`redact.apply` rewrites the file). Editing commands carry `time` (seconds, stamped by the page in `EngineSession.prepare`) because the wasm host has no clock: it dates the comment, and replicas replaying the same operations write the same bytes (natively the engine adds sub-second time to the `/NM` ids). Commands: `select.text|word|clear`, `edit.copy`, `find.search|next|previous|clear`, `annot.highlight|underline|strikeout|note|freetext|ink|rectangle|oval|line|delete|contents`, `form.fill|reset`, `page.select|rotate|delete|move|insertBlank|insertFrom|extract`, `redact.mark|apply|clear`. Page commands default to `selectedPages`. The classes are in `docs/editor-collab-classes-pdf.tsv`: comments and form values are `anchored` (absolute coordinates, names), everything that renumbers pages or removes content is `exclusive`.
## Adapter-facing session API (TypeScript, every kind)

`EngineSession` (`server/resources/js/ui/editor/engine/session.ts`) is the only way a page talks to an engine. Every kind runs in a Web Worker through `loader.ts`, which finds `generated/editor/<kind>/worker.js` and the wasm with `import.meta.glob` (a kind that was not built fails at open, never at build).

- Writes are promises on one ordered queue: `run(command, params)`, `undo()`, `redo()`, `runRemote`, `applyCommitted`, `applyPending`, `rewindPending`, `save(format)`. Await them or fire and forget; order is the call order. `settled()` resolves when the queue is empty.
- Reads are synchronous and cached, refreshed after every outcome: `state()`, `view()`, `commands()`, `commandForShortcut()`, `historyDepth()`, `outcome()`.
- Kind specific data: `window(query): Promise<unknown>` asks the engine's `view(query)`, caches the answer and registers the query; `lastWindow(query): unknown` reads the cache (`null` before the first answer) and is refreshed after every outcome that changed the document or the selection. Narrow the unknown with a type guard in the adapter.
- `tile(query): Promise<Raster>` is cached per revision; paint stale pixels until it resolves. `query(id): Promise<unknown>` runs a read-only command without notifying or touching the view.
- `prepare(command, params)` rewrites the parameters of local commands before they run (PDF uses it to add the selected pages).
- Adapter slots: `Canvas` replaces the page viewport, `Status` adds to the status bar, `Header`, `Rail`, `Panel`, `tabExtras`; `AdapterContext` carries `panel` and `setPanel`; `PageFrame` renders `children` inside a page.
- Collaboration: `routeThrough(route)` sends replayable non-local commands through `features/collab` (anchored params, pending ops); an adapter does nothing special.

## Collaboration client for adapters (`features/collab`)

An adapter does nothing special: `EnginePage` calls `useCollab({ fileId, revision, userId, host: session })` and, once `status` is `live`, `session.routeThrough(collabRoute(collab, waiting))`. From then on `session.run` sends every replayable command whose `collab` class is not `local` through the outbox: `anchoredParams`, `applyPending`, then a `POST /editing/{id}/ops`; `exclusive` commands take the document lock first. Committed operations arrive on the stream and are applied as `rewindPending`, `applyCommitted`, drop the acknowledged op, `applyPending` for the rest. `setAuthor(connection)` is called at every hello. Local commands (caret, selection, view) always run direct. The leader (lowest connection id in the roster) saves a replay checkpoint two seconds after the last operation; `snapshot_due` triggers one too; a 409 on a checkpoint is ignored. The page reads `collab.pending`, `collab.head` and `collab.saved` for the save state. Anything in an adapter that must not run in collaboration (a command with `replayable: true` and `collab: 'local'`) is disabled by `isBlocked`.

## Alone and shared editing

The editor page chooses its mode from the roster of the editing stream.

- **Alone** (no other connection): commands run directly on the engine, undo and redo work, and the file is saved with `PUT /office/{id}/bytes?revision=&checkpoint=&connection=`. With `connection=` the server adopts the saved version as the base of a new epoch (log cleared, every other stream gets `reset`) and answers `adopted {epoch, head, baseSeq}`. The saver keeps its stream: `CollabClient.beginSave()` / `finishSave(adopted, revision)` take the new epoch, and a `reset` for exactly that epoch (which can arrive before the response) is ignored. The stream reconnects with `since` and `epoch`.
- **Shared** (another connection joined): the editor flushes the pending save, routes replayable commands through the outbox, switches autocorrect off and disables undo and redo with a hint. A client that receives a `reset` while shared reopens the session on the latest saved version (no conflict dialog).
- **Back to alone** (the last other connection left): drain the outbox, checkpoint, give the checkpoint revision to the save controller, route directly again. The engine has no `history.clear`, so the coalescing of typing is broken with a caret move instead; the first undo only undoes the new edit, a second one may undo earlier shared typing locally.
- Known limits: comment commands are `local` in the engine and are blocked while shared; `setAuthorName` is called on hello and committed operations carry the author `name` from the roster, so tracked changes of other people show their name.
