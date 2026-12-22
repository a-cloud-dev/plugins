# What the wiki needs from the platform

Each entry says what is missing, what a user notices today, and the interface the plugin would use. Order: what costs users most comes first. Nothing here is worked around in the plugin; where a simpler way exists it is named.

## 1. A share for everyone

**Missing:** a space can be open to everybody through its default role. That role lives in the plugin, so the platform does not know it. Notifications, live updates and the global search reach only people who hold their own grant.
**A user notices:** a mention in an open space notifies nobody who was not invited by name. The page is missing in the search of the cloud for them.
**Interface:** `Grantee::everyone()` in `acloud::sharing`, returned by `accessible`, and accepted by search entries, `notify` and `live`.

## 2. Live updates for a shown page

**Missing:** `show(...).watch(subject, props)` exists in the SDK. The server reads the list and drops it: `server/src/services/component_runtime/page_wire.rs`, `("watch", Val::List(_)) => {}`.
**A user notices:** a comment or a new version of someone else appears only after a reload.
**Interface:** as the SDK already describes it. The plugin calls `watch` and `live::changed` today, so nothing changes here when the server follows.

## 3. The editor

`RichText` in `@a-cloud/ui`.

- **One look for reading and writing.** The reading mode has a smaller schema than the live editor: panel, expandable part, contents, code, mention, status and due date make the whole document blank. The plugin splits documents and draws these parts with elements of the library. Wanted: `RichText` without `onChange` shows everything the live editor can write, with the same spacing, table header and code style.
- **Uploaded pictures in tables and panels** in reading mode.
- **`placeholder` and `autofocus`** for the live editor, or an element for a large title. A new page starts in a labelled text field today.
- **The compact comment field takes the focus when it opens.** After the first click the next key goes to the shortcuts of the page.
- **Mentions stay mentions in the compact field.** They become plain text; the plugin finds the people again by name.
- **Comments on a passage:** `onSelection(range)` and `marks={[{ id, from, to }]}` with a click event, so that a comment starts from the selected text and the passage is marked.
- **Search for a page while typing a link**, `searchLinks(query) => Promise<Link[]>`, like `searchPeople`.
- **Own blocks in the slash menu**, `blocks={[{ key, label, icon, render }]}`, for the list of child pages, pages with a label and an included page.
- **Tick a checklist item while reading:** `onCheck(path, checked)` for `RichText readOnly`, so that a task is done with one click and not with edit, tick, publish.
- **Internal links open in the same tab**, and headings have an address (`#heading`).

## 4. A tree for the side column

**Missing:** `NavItem` always draws an icon, has no menu of its own and no levels.
**A user notices:** the emoji of a page shows only on the page, not in the tree. Pages are moved with a dialog, not by dragging. There is no "+" at a page in the tree.
**Interface:** `<Tree items onOpen onToggle onMove(id, parent, index) onAdd actions />` with `mark` per item, arrow keys, loading of children on demand.

## 5. Page layout

- **A centred column** of about 760 pixels with a full-width switch: `<Page width="reading" | "full">`. `Stack aside` gives the width, not the centring.
- **A banner** for the cover colour of a page.
- **`Crumbs`** on narrow screens, and a **diff** element with added and removed words.

## 6. Dropping files

**Missing:** `FileField` takes files from the file dialog only; a page cannot take dropped files.
**A user notices:** attachments are chosen in a dialog. Pictures can be pasted and dropped into the text already.
**Interface:** `FileField` accepts a drop, and `<DropArea onFiles>` around a page.

## 7. Full text search in the plugin's own tables

**Missing:** `to_tsvector`, `@@` and `tsquery` are refused by the SQL gate. Operators on `jsonb` are not leakproof, so row security keeps PostgreSQL from using their index: with 10,000 pages a search took 6 seconds.
**Today:** one line of words per page, read from start to end. The numbers are in `SCORECARD.md`; the time grows with the number of pages.
**Interface:** either allow `to_tsvector('simple', …)`, `plainto_tsquery`, `@@` and a `tsvector` column, or a query on the search of the platform: `acloud::search::find(query, about, limit) -> Vec<Hit>`, checked for the caller.

## 8. Render, files and other plugins

- **Export as PDF and Word**, and print: waits for `render`. Markdown and HTML work today.
- **Import from Word**: waits for `render` or `extract`.
- **Files, tasks and events inside a page**: waits for `files` and for embedding between plugins.

## 9. Working on a page at the same time

**Missing:** shared editing with the cursors of others. The plugin keeps one draft per person, says who else has a draft, and refuses to overwrite a newer version without showing the changes.
**Interface:** a document session of the platform that `RichText` can join: `<RichText session={key}>`, with a stored snapshot the plugin reads when publishing.

## 10. Smaller things

- **Language:** `useLocale()` for dates and names of languages in the page; the plugin reads it from a text key today.
- **Hotkeys with Ctrl** that also work in the editor: `<Hotkey keys="mod+enter" />` to publish and `mod+shift+enter` to publish with a note, as in Confluence. Only single keys and pairs are allowed today, and they rest while someone types.
- **Names in the menu of the plugin** come from `page.json` in one language only.
- **`Toast` with an action** ("Undo" after moving to the trash).
- **`acloud-plugin dev`** says "this a.cloud offers wiki from another source" when the server answers "migration 1 differs from what was applied". The reason of the server would have shown the mistake at once.
- **Unique groups:** `ON CONFLICT (columns)` is refused for constraints made with `#[table(unique(…))]`, because the tenant column belongs to them. `ON CONFLICT DO NOTHING` works.
