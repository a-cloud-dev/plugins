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

- **A tone for success** in `Callout`; it has information, warning and danger only.
- **One look for reading and writing.** The reading mode has a smaller schema than the live editor: panel, expandable part, contents, code, mention, status and due date make the whole document blank. The plugin splits documents and draws these parts with elements of the library. Wanted: `RichText` without `onChange` shows everything the live editor can write, with the same spacing, table header and code style.
- **The text at once.** `RichText readOnly` appears after the rest of the page, on a first visit up to 0.6 s later, and a second one on the same page later still. What stands below jumps. Wanted: loaded with the page, or its height kept free.
- **Uploaded pictures in tables and panels** in reading mode.
- **The compact comment field takes the focus when it opens.** After the first click the next key goes to the shortcuts of the page.
- **Mentions stay mentions in the compact field.** They become plain text; the plugin finds the people again by name.
- **Comments on a passage:** `onSelection(range)` and `marks={[{ id, from, to }]}` with a click event, so that a comment starts from the selected text and the passage is marked.
- **Search for a page while typing a link**, `searchLinks(query) => Promise<Link[]>`, like `searchPeople`.
- **Own blocks in the slash menu**, `blocks={[{ key, label, icon, render }]}`, for the list of child pages, pages with a label and an included page.
- **Tick a checklist item while reading:** `onCheck(path, checked)` for `RichText readOnly`, so that a task is done with one click and not with edit, tick, publish.
- **Internal links open in the same tab**, and headings have an address (`#heading`).

## 4. The tree

`Tree` arrived and does nearly everything: levels, emoji, dragging, keys, loading on demand. Left:

- **Show the current page.** Open branches come from the memory of the browser only. Whoever opens a page from the search or from a link does not see it in the tree, although the plugin sends the whole way to it. The way to `current` should be open.
- **A menu per page**, `actions` as in `ListItem`: rename, copy, move, trash.
- **Moving on a touch screen.** Dragging needs a mouse.

## 5. Page layout

`Page width` and `TitleField` arrived. Left:

- **A banner** for the cover colour of a page, and room for its emoji beside the title while writing.
- **`Crumbs` in the title bar** that shorten themselves. Tags in `AppHeader` lie over the buttons on a phone, so the bar shows the place as plain text and the links stand under the title.
- **A toast that leaves the title bar free.** With an open side panel it covers "Edit" and the menu for seconds.
- **An icon for comments**, and a number on an `IconButton`.
- **A diff** element with added and removed words.

## 6. Dropping files

**Missing:** `FileField` takes files from the file dialog only; a page cannot take dropped files.
**A user notices:** attachments are chosen in a dialog. Pictures can be pasted and dropped into the text already.
**Interface:** `FileField` accepts a drop, and `<DropArea onFiles>` around a page.

## 7. Full text search in the plugin's own tables

**Missing:** `to_tsvector`, `@@` and `tsquery` are refused by the SQL gate. Operators on `jsonb` are not leakproof, so row security keeps PostgreSQL from using their index: with 10,000 pages a search took 6 seconds.
**Today:** the words of a page, one line per first letter, found by that letter. With 10,000 pages a search takes 50 to 80 ms (`SCORECARD.md`), but the time still grows with the number of pages, and the lines take 37 MB.
**Interface:** either allow `to_tsvector('simple', …)`, `plainto_tsquery`, `@@` and a `tsvector` column, or a query on the search of the platform: `acloud::search::find(query, about, limit) -> Vec<Hit>`, checked for the caller.

## 8. Render, files and other plugins

- **Export as PDF and Word**, and print: waits for `render`. Markdown and HTML work today.
- **Import from Word**: waits for `render` or `extract`.
- **Files, tasks and events inside a page**: waits for `files` and for embedding between plugins.

## 9. Working on a page at the same time

**Missing:** shared editing with the cursors of others. The plugin keeps one draft per person, says who else has a draft, and refuses to overwrite a newer version without showing the changes.
**Interface:** a document session of the platform that `RichText` can join: `<RichText session={key}>`, with a stored snapshot the plugin reads when publishing.

## 10. Jobs stop after a restart (a fault)

**Seen:** a.cloud 2f877ebd, release build. If a job of a plugin is due when the server starts, the job worker opens the sealed database password of the plugin outside the application and panics: `server/src/identity/vault.rs:8`, "`laravel::crypt::decrypt_string()` can only be used inside the application". `work_slot` never reaches `release`, so after four panics (`AT_ONCE_PER_PLUGIN`) no job of this plugin runs until the next restart, and nothing tells the administrator.
**Proof:** with 24 due jobs at start: 4 panics, a job due 20 seconds later never ran. The same job with none due at start, after a first visit had opened the password: ran on time, no panic.
**A user notices:** a page planned for 08:00 is not published if the server was restarted in the night. The search does not learn of changes to whole branches.
**Wanted:** start the slots with `laravel::task::spawn`, and give the place back when a handler panics.

## 11. The assistant and word stems

- **Tools for the assistant:** the former app offered "list the wiki spaces" and "export a wiki page" to it. A plugin has no way to offer a tool.
- **Search by word stems and by meaning:** the former app used the platform for it ("ship" finds "ships", "berth" finds "mooring"). The search of the plugin finds beginnings of words. Goes with 7.

## 12. Smaller things

- **Limits in the test app:** `TestApp` does not know "one transaction holds too much work" (1000 effects or 1 MiB) nor "a title is 300 bytes at most". Two faults of the wiki were green in the tests for that reason.

- **Language:** `useLocale()` for dates and names of languages in the page; the plugin reads it from a text key today.
- **Hotkeys with Ctrl** that also work in the editor: `<Hotkey keys="mod+enter" />` to publish and `mod+shift+enter` to publish with a note, as in Confluence. Only single keys and pairs are allowed today, and they rest while someone types.
- **Names in the menu of the plugin** come from `page.json` in one language only.
- **`Toast` with an action** ("Undo" after moving to the trash).
- **`acloud-plugin dev`** says "this a.cloud offers wiki from another source" when the server answers "migration 1 differs from what was applied". The reason of the server would have shown the mistake at once.
- **Unique groups:** `ON CONFLICT (columns)` is refused for constraints made with `#[table(unique(…))]`, because the tenant column belongs to them. `ON CONFLICT DO NOTHING` works.
- **A field for a time of day,** or `DateField` with a time. The plugin uses `DateField` and a `Select` with half hours.
- **Jobs cannot unregister a shared thing.** `Item::can` and `Item::unregister` ask for a person, so the nightly job that empties the trash leaves the restrictions of erased pages registered. `TestApp` allows it.
- **Parts of the pages (`#[acloud::pages(part)]`)** can be named only by a sibling module, because `acloud_route` is visible to the parent alone. Two files, each with its own `mod handlers`, cannot be joined.
- **The divider of the side column** has no name for screen readers.
