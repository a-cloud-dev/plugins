# What the wiki needs from the platform

Each entry says what is missing, what a user notices today, and the interface the plugin would use. Order: what costs users most comes first. Nothing here is worked around in the plugin; where a simpler way exists it is named.

## 1. Types a plugin can no longer build

**Missing:** since SDK 1dc74ef `Blob`, `Actor` and `Picture` are `#[non_exhaustive]` outside the platform. The news named only `Grantee::Everyone` and the enums. The wiki built all three.
**What it does now:** own types for the person and the picture. For a file it keeps id, name, type and size in its own table and needs a `Blob` for `Answer::file`. It reads one from JSON, because `Blob` is `Deserialize`. `blobs::get` would cost one call to the platform for every file of a page, and `Blob::handed` is hidden from the documentation.
**Interface:** `Blob::handed` in the documentation, or `Answer::file` that takes the id of a blob.
**Arrived and in use:** the share for everyone, `who_may` for these people, `Banner`, `Crumbs`, `Diff`, the icon for comments with its number, the emoji before the title, ticking while reading, `search::find`, limits in the test app.

## 2. Live updates for a shown page

Arrived in 49d1ecae and works well: a change shows after 0.23 s. Left:

- **When the right is gone.** If a page is locked or deleted while someone reads it, the reload gets 404. The old text stays, with "Something went wrong. Please try again." Wanted: the "not found" page, as after a click.

## 3. The editor

`RichText` in `@a-cloud/ui`.

- **The text at once.** `RichText readOnly` appears after the rest of the page, up to 0.3 s later. What stands below jumps. Wanted: loaded with the page, or its height kept free.
- **Mentions stay mentions in the compact field.** They become plain text; the plugin finds the people again by name.
- **`mod+enter` in the text and in the title.** Both keep every form of Enter for themselves (the text makes a page break of it), so `<Hotkey keys="mod+enter">` never fires where people write. Wanted: publish with it, as in Confluence.
- **The compact field does not look like a field.** Before the first click, `RichText onSave` is grey text without an edge (`Reading` in `RichField.tsx`). Wanted: the edge of a `TextField` around it when it is empty. The picture of the person stands beside it already and `mod+enter` sends. A `TextField multiline` has the edge, but no mentions and no formatting.
- **Comments on a passage:** `onSelection(range)` and `marks={[{ id, from, to }]}` with a click event, so that a comment starts from the selected text and the passage is marked.
- **Search for a page while typing a link**, `searchLinks(query) => Promise<Link[]>`, like `searchPeople`.
- **Own blocks in the slash menu**, `blocks={[{ key, label, icon, render }]}`, for the list of child pages, pages with a label and an included page.
- **Ticking with the keyboard.** `RichText readOnly onCheck` works with the mouse only (`editorClick`). The box is no `checkbox` for a screen reader and Tab does not reach it. In the wiki the list of tasks has a button instead; on the page there is no way.
- **More blocks:** columns, an excerpt that other pages can show.
- **Internal links open in the same tab**, and headings have an address (`#heading`).

## 4. The tree

`Tree` arrived and does nearly everything: levels, emoji, dragging, keys, loading on demand. Left:

- **Show the current page.** Open branches come from the memory of the browser only (`plugin:<id>:tree:<label>`). Whoever opens a page from the search or from a link does not see it in the tree, although the plugin sends the whole way to it. Wanted: the way to `current` is open whenever `current` changes, and the row is scrolled into view. This is point 1 of the third review and the most noticeable gap. What the plugin does itself: the pages below the home page stand on the first level, so they always show; pages deeper down still wait for this.
- **Moving on a touch screen.** Dragging needs a mouse.

## 5. Page layout

`Page width` and `TitleField` arrived. Left:

- **A card** as a tile that leads somewhere (icon, title, second line, `to`). The overview uses a `List` with one entry for each, which looks the same but is read out as six lists.
- **`Button` with `to` and an icon.**
- **Room for the title bar beside a side panel.** At 768 pixels the panel is 480 wide and the buttons of the bar can run into it. Wanted: the panel as an overlay below 1024 pixels.
- **A toast that leaves the title bar free.** With an open side panel it covers "Edit" and the menu for seconds.
- **A box to tick in a `ListItem`**, `checked` and `onCheck`. The list of tasks has a button that shows only under the mouse on a desktop.

## 6. Dropping files

**Missing:** `FileField` takes files from the file dialog only; a page cannot take dropped files.
**A user notices:** attachments are chosen in a dialog. Pictures can be pasted and dropped into the text already.
**Interface:** `FileField` accepts a drop, and `<DropArea onFiles>` around a page.

## 7. Full text search in the plugin's own tables

**Missing:** `to_tsvector`, `@@` and `tsquery` are refused by the SQL gate. Operators on `jsonb` are not leakproof, so row security keeps PostgreSQL from using their index: with 10,000 pages a search took 6 seconds.
**Today:** the words of a page, one line per first letter, found by that letter. With 10,000 pages a search takes 40 to 140 ms, the most for a word that is on every page (`SCORECARD.md`), and the time still grows with the number of pages.
**`search::find` arrived** and helps in one case: when the own search finds fewer than ten pages, it adds other forms of the word. It cannot replace the own search. It has no filters (label, time, person, below a page), and it finds the beginning of a word only in titles, not in texts.
**Interface:** allow `to_tsvector('simple', …)`, `plainto_tsquery`, `@@` and a `tsvector` column.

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

## 11. The assistant

- **Tools for the assistant:** "list the wiki spaces" and "export a wiki page" would be the first two. A plugin has no way to offer a tool.
- **Search by meaning** ("berth" finds "mooring").

## 12. Smaller things

- **The language of the browser:** `me().language` is empty for people who never chose one, although the page is shown in the language of their browser. Templates and errors from the server came in English then. The plugin sends the language along where it writes texts; the errors still come in English.
- **Language:** `useLocale()` for dates and names of languages in the page; the plugin reads it from a text key today.
- **Names in the menu of the plugin** come from `page.json` in one language only.
- **`Toast` with an action** ("Undo" after moving to the trash).
- **`acloud-plugin dev`** says "this a.cloud offers wiki from another source" when the server answers "migration 1 differs from what was applied". The reason of the server would have shown the mistake at once.
- **A field for a time of day,** or `DateField` with a time. The plugin uses `DateField` and a `Select` with half hours.
- **Jobs cannot unregister a shared thing.** `Item::can` and `Item::unregister` ask for a person, so the nightly job that empties the trash leaves the restrictions of erased pages registered. `TestApp` allows it.
- **The divider of the side column** has no name for screen readers.

## 13. A page for people without an account

**Missing:** a plugin cannot declare a public address, although `acloud::pages::visitor()` and `Actor::is_anonymous` speak of one.
**A user notices:** a page cannot be sent to a customer. Confluence offers a link per page, for everyone on the internet or for everyone with an account, to read, comment or edit, and it can be taken back.
**Interface:** `#[get("/shared/{key}", public)]`, an attribute an administrator can forbid. The plugin checks the key; `Answer::file` works there; the page asks search engines to stay away.
