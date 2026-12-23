# What the wiki needs from the platform

Each entry says what is missing, what a user notices today, and the interface the plugin would use. Order: what costs users most comes first. Nothing here is worked around in the plugin; where a simpler way exists it is named.

## 1. A share for everyone

**Missing:** a space can be open to everybody through its default role. That role lives in the plugin, so the platform does not know it. Notifications, live updates and the global search reach only people who hold their own grant.
**A user notices:** a mention in an open space notifies nobody who was not invited by name. The page is missing in the search of the cloud for them.
**Also:** `item.who_may(action, people)` is refused with 403 for people without a grant of their own on the thing. So the home page of a space cannot tell them who looks after it.
**Announced** as `Grantee::Everyone`. The plugin handles "Everyone" in its lists already; `accessible`, search entries, `notify` and `live` follow when the SDK is public.
**Interface:** `Grantee::everyone()` in `acloud::sharing`, returned by `accessible`, and accepted by search entries, `notify` and `live`.

## 2. Live updates for a shown page

Arrived in 49d1ecae and works well: a change shows after 0.23 s. Left:

- **When the right is gone.** If a page is locked or deleted while someone reads it, the reload gets 404. The old text stays, with "Something went wrong. Please try again." Wanted: the "not found" page, as after a click.
- **Spaces open to everyone.** `watch` on a registered thing tells only people with a grant of their own, see 1. The plugin watches its own subjects (`text:<page>`, `tree:<space>`) instead, which the server allows to anyone who has the page open.

## 3. The editor

`RichText` in `@a-cloud/ui`.

- **The text at once.** `RichText readOnly` appears after the rest of the page, up to 0.3 s later. What stands below jumps. Wanted: loaded with the page, or its height kept free.
- **Mentions stay mentions in the compact field.** They become plain text; the plugin finds the people again by name.
- **`mod+enter` in the text and in the title.** Both keep every form of Enter for themselves (the text makes a page break of it), so `<Hotkey keys="mod+enter">` never fires where people write. Wanted: publish with it, as in Confluence.
- **The compact field does not look like a field.** Before the first click, `RichText onSave` is grey text without an edge (`Reading` in `RichField.tsx`). Wanted: the edge of a `TextField` around it when it is empty. The picture of the person stands beside it already and `mod+enter` sends. A `TextField multiline` has the edge, but no mentions and no formatting.
- **Comments on a passage:** `onSelection(range)` and `marks={[{ id, from, to }]}` with a click event, so that a comment starts from the selected text and the passage is marked.
- **Search for a page while typing a link**, `searchLinks(query) => Promise<Link[]>`, like `searchPeople`.
- **Own blocks in the slash menu**, `blocks={[{ key, label, icon, render }]}`, for the list of child pages, pages with a label and an included page.
- **Tick a checklist item while reading:** `onCheck(path, checked)` for `RichText readOnly`, so that a task is done with one click and not with edit, tick, publish.
- **Internal links open in the same tab**, and headings have an address (`#heading`).

## 4. The tree

`Tree` arrived and does nearly everything: levels, emoji, dragging, keys, loading on demand. Left:

- **Show the current page.** Open branches come from the memory of the browser only (`plugin:<id>:tree:<label>`). Whoever opens a page from the search or from a link does not see it in the tree, although the plugin sends the whole way to it. Wanted: the way to `current` is open whenever `current` changes, and the row is scrolled into view. This is point 1 of the third review and the most noticeable gap. What the plugin does itself: the pages below the home page stand on the first level, so they always show; pages deeper down still wait for this.
- **Moving on a touch screen.** Dragging needs a mouse.

## 5. Page layout

`Page width` and `TitleField` arrived. Left:

- **A banner** for the cover of a page. The plugin draws a picture in the chosen colour and shows it with `Image`, which works; it cannot reach over the full width of the page or stand behind the title. Also wanted: room for the emoji beside the title while writing.
- **A card** as a tile that leads somewhere (icon, title, second line, `to`). The overview uses a `List` with one entry for each, which looks the same but is read out as six lists.
- **`Button` with `to` and an icon.**
- **`Crumbs` in the title bar** that shorten themselves. Tags in `AppHeader` lie over the buttons on a phone (tried again), so the bar shows the space and the pages above stand once, as links, over the title.
- **Room for the title bar beside a side panel.** At 768 pixels the panel is 480 wide and the buttons of the bar can run into it. Wanted: the panel as an overlay below 1024 pixels.
- **A toast that leaves the title bar free.** With an open side panel it covers "Edit" and the menu for seconds.
- **An icon for comments**, and a number on an `IconButton`.
- **A diff** element with added and removed words.

## 6. Dropping files

**Missing:** `FileField` takes files from the file dialog only; a page cannot take dropped files.
**A user notices:** attachments are chosen in a dialog. Pictures can be pasted and dropped into the text already.
**Interface:** `FileField` accepts a drop, and `<DropArea onFiles>` around a page.

## 7. Full text search in the plugin's own tables

**Missing:** `to_tsvector`, `@@` and `tsquery` are refused by the SQL gate. Operators on `jsonb` are not leakproof, so row security keeps PostgreSQL from using their index: with 10,000 pages a search took 6 seconds.
**Today:** the words of a page, one line per first letter, found by that letter. With 10,000 pages a search takes 40 to 140 ms, the most for a word that is on every page (`SCORECARD.md`), and the time still grows with the number of pages.
**Interface:** either allow `to_tsvector('simple', …)`, `plainto_tsquery`, `@@` and a `tsvector` column, or a query on the search of the platform: `acloud::search::find(query, about, limit) -> Vec<Hit>`, checked for the caller.

## 8. Render, files and other plugins

- **Export as PDF and Word**, and print: waits for `render`. Markdown and HTML work today.
- **Import from Word**: waits for `render` or `extract`.
- **Larger uploads:** a file for a plugin can have 64 MB (`MAX_UPLOAD_MEGABYTES`), while a stored file can have 256 MB. The export of a Confluence space with pictures is often larger. Wanted: the same limit for both, for a field that asks for it.
- **One archive over 256 MB:** the export of a space becomes several zip files then.
- **Files, tasks and events inside a page**: waits for `files` and for embedding between plugins.

## 9. Working on a page at the same time

**Missing:** shared editing with the cursors of others. The plugin keeps one draft per person, says who else has a draft, and refuses to overwrite a newer version without showing the changes.
**Interface:** a document session of the platform that `RichText` can join: `<RichText session={key}>`, with a stored snapshot the plugin reads when publishing.
**The rights of a session:** a wiki page is not a registered thing. Its rights come from its space and from its restrictions. So a session needs what notifications and search entries have already: `about` with several subjects, and the action asked for in each of them (`edit`). When one of them is lost, the session ends.
**Writing into a session from outside:** restoring a version and ticking an item change the published text. With a session open, the plugin must be able to bring that change into it.

## 10. Jobs stop after a restart (a fault)

Reported for 2f877ebd, corrected in 49d1ecae. Tried again: a page planned for a time at which the server was down was published after the start, without a panic.

## 11. The assistant and word stems

- **Tools for the assistant:** the former app offered "list the wiki spaces" and "export a wiki page" to it. A plugin has no way to offer a tool.
- **Search by word stems and by meaning:** the former app used the platform for it ("ship" finds "ships", "berth" finds "mooring"). The search of the plugin finds beginnings of words. Goes with 7.

## 12. Smaller things

- **The language of the browser:** `me().language` is empty for people who never chose one, although the page is shown in the language of their browser. Templates and errors from the server came in English then. The plugin sends the language along where it writes texts; the errors still come in English.
- **Limits in the test app:** `TestApp` does not know "one transaction holds too much work" (1000 effects or 1 MiB) nor "a title is 300 bytes at most", nor that `who_may` is refused without an own grant (see 1), nor the computing time of a job. Four faults of the wiki were green in the tests for that reason.

- **Language:** `useLocale()` for dates and names of languages in the page; the plugin reads it from a text key today.
- **Names in the menu of the plugin** come from `page.json` in one language only.
- **`Toast` with an action** ("Undo" after moving to the trash).
- **`acloud-plugin dev`** says "this a.cloud offers wiki from another source" when the server answers "migration 1 differs from what was applied". The reason of the server would have shown the mistake at once.
- **Unique groups:** `ON CONFLICT (columns)` is refused for constraints made with `#[table(unique(…))]`, because the tenant column belongs to them. `ON CONFLICT DO NOTHING` works.
- **A field for a time of day,** or `DateField` with a time. The plugin uses `DateField` and a `Select` with half hours.
- **Jobs cannot unregister a shared thing.** `Item::can` and `Item::unregister` ask for a person, so the nightly job that empties the trash leaves the restrictions of erased pages registered. `TestApp` allows it.
- **The divider of the side column** has no name for screen readers.
