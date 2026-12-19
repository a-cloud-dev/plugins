# Markdown Pro for a.cloud

A **1-click filetype editor plugin** that turns every `.md` and `.markdown` file in a.cloud Drive into a fast split-pane Markdown editor with live preview and ETag-safe versioned saving.

## Capabilities

- **Dynamic Filetype Handler (`[[contributes.editors]]`)** — Registers `.md` and `.markdown` (`text/markdown`) directly with the a.cloud Drive editor router (`/files/{id}/edit/markdown-pro`).
- **Sandboxed Split-Pane Editor** — Runs inside an isolated sandboxed canvas with a Material 3 host bar, keyboard shortcut `Cmd/Ctrl+S`, optimistic ETag locking, and full a.cloud IAM permission checks (`OFFICE_VIEW` / `OFFICE_EDIT`).
- **PostgreSQL Plugin Storage (`acloud_host_call`)** — Uses the in-process Wasmtime host bridge (`kv.set` / `kv.get`) to persist plugin state directly in PostgreSQL with strict per-plugin isolation.
- **Zero Core Overhead** — Loaded lazily only when opening a Markdown file; immutable Brotli-cached assets.
