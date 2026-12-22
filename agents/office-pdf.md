# Office and PDF plugins: hill climbing against the reference products

Decided by the owner on 2026-12-22. Starts after the core is on main and the SDK is released.

| Plugin | Measured against |
| --- | --- |
| Documents | Microsoft Word |
| Sheets | Microsoft Excel |
| Slides | Microsoft PowerPoint |
| PDF | Adobe Acrobat |

## Loop
1. Write the scorecard first: functions, file fidelity (open, save, compare), speed, operation by keyboard and mouse.
2. Measure, pick the largest gap, close it, measure again. Keep a change only if the score rises and nothing else falls.
3. Commit the score with every step, so progress is visible.

Test files are generated or publicly licensed, with their source noted. The reference is public documentation and the open file format standard; no copied code, icons or logos.

## Order
1. One agent settles and builds the shared part, so three agents do not build it three times.
2. Then one agent each for Documents, Sheets and Slides. PDF can start at once, since its format is separate.

## Shared (proposal, to be checked against the existing code)
- Package reading and writing, themes, colours, fonts, drawings, pictures, charts
- Character and paragraph formatting
- Ribbon, commands, shortcuts, selection, undo, comments, working together

## Per app
- Documents: page flow. Sheets: grid and calculation. Slides: free placement and presenting.

## Speed
Shared code is linked at build time as a library, not called across plugins at run time. Only the visible part is drawn. Limits for opening, typing and scrolling are part of the scorecard and measured locally.

## Packaging (confirmed by the owner on 2026-12-22)
- One plugin `office` for documents, sheets and slides. PDF is a plugin of its own. No editor plugin that others depend on.
- The shared kit is a library in the plugins repository, linked at build time by `office` and `pdf`.
- Each engine loads only when a file of its kind is opened.

## Needed from the platform first, as generic functions
- A drawing surface for plugin pages with pointer, keyboard, IME and clipboard input. Today pages consist only of our UI elements.
- Large assets: a page bundle is limited to 4 MiB (`crates/plugins/src/package/component_admission/page.rs`), a package to 16 MiB (`crates/plugins/src/registry/client.rs`). Load wasm and fonts on demand, cached by digest.
- Several apps in one plugin, each with its own launcher entry, logo and file kinds.
- Open and save a chosen file, versions, locks, a live channel for working together.

## Working together (confirmed by the owner on 2026-12-22, to be built after main)
- No collaboration plugin: every editor would depend on it.
- The core offers a generic live channel to any plugin: who is present, changes delivered in one order, rights checked live, replay after a lost connection. It knows nothing about documents.
- Merging of changes, foreign cursors and selections belong to the shared editor kit. The parked `editing` module of the core is the template.

## What the removed editors used from the core (report of the removal, not yet compared with the engine)
1. Open a chosen file: content, name, revision, permission, reason for read only, size limits
2. Save back only if the revision still matches; tell autosave from checkpoint
3. Versions: list, restore, one running autosave version per person (`put_session`, `drafts.rs` are still in the core without a caller)
4. Create a file in a chosen folder, empty or from a template of the plugin
5. File kinds: "open with" from Files, Home and search, entries in the New menu
6. Locks, including WebDAV locks
7. Live channel: ordered log per file, catch-up, presence, cut-off on revoked access, reset after an outside write, compaction
8. Large assets: wasm, workers, CSP, precompression, caching, fonts
9. Sandboxed server-side processing of untrusted files
10. Permissions, network zone and audit events defined by a plugin
11. AI tools and block actions contributed by a plugin, with confirmation
12. Scheduled cleanup of a plugin's own data
