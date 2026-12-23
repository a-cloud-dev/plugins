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

- **A refused page that leads to itself.** When a `GET` answers `Error::invalid` and the page was open already, a.cloud leads back to where the person came from, which is the same address, until the browser gives up with "too many redirects". The wiki met it when a page is deleted while it is edited, and leads to the page itself now. Wanted: a refused `GET` shows the message on a page of its own.

## 3. The editor

`RichText` in `@a-cloud/ui`.

- **The text at once.** `RichText readOnly` appears after the rest of the page, up to 0.3 s later. What stands below jumps. Wanted: loaded with the page, or its height kept free.
- **Mentions stay mentions in the compact field.** They become plain text; the plugin finds the people again by name.
- **`mod+enter` in the text and in the title.** Both keep every form of Enter for themselves (the text makes a page break of it), so `<Hotkey keys="mod+enter">` never fires where people write. Wanted: publish with it, as in Confluence.
- **The compact field does not look like a field.** Before the first click, `RichText onSave` is grey text without an edge (`Reading` in `RichField.tsx`). Wanted: the edge of a `TextField` around it when it is empty. The picture of the person stands beside it already and `mod+enter` sends. A `TextField multiline` has the edge, but no mentions and no formatting.
- **Comments on a passage:** see below, *What a passage needs*.
- **A block that a plugin fills,** see below, *What a list inside a page needs*.
- **Search for a page while typing a link**, `searchLinks(query) => Promise<Link[]>`, like `searchPeople`.
- **Own blocks in the slash menu**, `blocks={[{ key, label, icon, render }]}`, for the list of child pages, pages with a label and an included page.
- **Very fast typing stops the page.** More than 200 messages in one second end the realm with "This app page stopped" (`flooding` in `remote/realm/realm.ts`). 318 keys at 4 ms each in a `RichText` are enough, at 8 ms they are not. People do not type like that, but programs that fill in text, dictation and tests do. The words are gone, because the plugin has no moment to keep them. Wanted: changes of one field are put together before they are sent, or the realm slows down and does not end.
- **Words that were not saved** are kept with `useRemember` now. It lives in the tab only and has one place per view. Wanted: a place that survives closing the tab, is emptied at sign-out and belongs to one person.
- **Ticking with the keyboard.** `RichText readOnly onCheck` works with the mouse only (`editorClick`). The box is no `checkbox` for a screen reader and Tab does not reach it. In the wiki the list of tasks has a button instead; on the page there is no way.
- **More blocks:** columns, an excerpt that other pages can show.
- **Internal links open in the same tab**, and headings have an address (`#heading`).

### What a passage needs

One interface for every app that ties something to a piece of text (comments, tasks from a selection, suggestions, footnotes). It works in `readOnly` and while writing.

```ts
type Anchor = { block: string; start: number; end: number; quote: string; before: string; after: string }
type Passage = { id: string; anchor: Anchor; tone?: 'comment' | 'active' }

<RichText
  passages={Passage[]}
  passageAction={{ label: string, icon: IconName }}
  onPassage={(anchor: Anchor) => void}
  onOpenPassage={(ids: string[]) => void}
  onPassagesMoved={(moved: { id: string; anchor: Anchor | null }[]) => void}
/>
```

- `passageAction` is the button in the small bar over a selection, with a key (Confluence has one, too). It hands over an `Anchor`.
- `block` is an id the editor gives a block once and keeps when the text around it changes, is split, moved or published. It is an attribute in the document, so the server can read it. `start` and `end` count characters inside the block. A selection over several blocks gives one anchor for the first block up to its end; that is enough.
- `quote` is the selected text, `before` and `after` up to 32 characters around it. **They let the passage survive an edit** made elsewhere, by an import or in another version: the editor looks in the block first, then for the quote with its surroundings in the whole text. If it finds nothing, the passage is gone.
- `onPassagesMoved` tells after loading and after a change where a passage is now, or `null`. The app then shows the comment without a mark, with its quote.
- Several passages may overlap; a click gives all ids. Tab reaches a marked passage, Enter opens it, and a screen reader hears that there is a comment.
- A picture is a block with `start` and `end` 0 and an empty quote.

The wiki keeps `quote` and `block` with every comment already and gives both back to the page. It would add the rest of the anchor and take "Quote words from the page" out.

### What a list inside a page needs

Confluence puts a report of tasks, the child pages, or pages with a label into the text. All are one thing: a block whose content the app draws and whose settings stand in the document.

```ts
<RichText blocks={[{
  kind: 'tasks',
  label: string, icon: IconName, words: string[],
  start: Json,
  render: (settings: Json, change?: (next: Json) => void) => ReactNode,
  plain: (settings: Json) => string,
}]} />
```

- The document holds `{"type": "appBlock", "attrs": {"app": "wiki", "kind": "tasks", "settings": {"who": "", "space": "HAR", "done": ""}}}` and nothing of the result. So **everyone sees only what they may see**, and it is up to date.
- `render` gets elements of `@a-cloud/ui`, no drawing surface, because the list needs links and boxes to tick. `change` is only there while writing.
- `label`, `icon` and `words` put it into the slash menu, `start` are the first settings.
- An unknown kind keeps its place and shows `plain`, so a text survives in an app that does not know the block. `plain` also serves search and export.
- At most 20 of them in a text, each at most 4 KB of settings.

On the side of the wiki the rest exists: `/tasks` filters by person, space and state for the one who asks, and ticks. The child pages stand in the text as a link with a special address today and would move into such a block.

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
- **Found words marked in a `ListItem`:** `marked={string[]}`, words that are set off in `title` and `description` wherever they begin a word. Every list of search results needs it. Today the result shows the right passage, but not where the word stands in it.
- **A box to tick in a `ListItem`**, `checked` and `onCheck`. The list of tasks has a button that shows only under the mouse on a desktop.

## 6. Dropping files

**Missing:** `FileField` takes files from the file dialog only; a page cannot take dropped files.
**A user notices:** attachments are chosen in a dialog. Pictures can be pasted and dropped into the text already.
**Interface:** `FileField` accepts a drop, and `<DropArea onFiles>` around a page.

## 7. Full text search in the plugin's own tables

**Missing:** `to_tsvector`, `@@` and `tsquery` are refused by the SQL gate. Operators on `jsonb` are not leakproof, so row security keeps PostgreSQL from using their index: with 10,000 pages a search took 6 seconds.
**Today:** the words of a page, one line per first letter, found by that letter. With 10,000 pages a search takes 40 to 140 ms, the most for a word that is on every page (`SCORECARD.md`), and the time still grows with the number of pages.
**`search::find` arrived** and helps in one case: when the own search finds fewer than ten pages, it adds other forms of the word. It cannot replace the own search. It has no filters (label, time, person, below a page), and it finds the beginning of a word only in titles, not in texts.
**It is slow:** 700 ms with 19,130 entries of one plugin, 7 times what an action may take. The query works out who may see every entry before it looks for the words (`marked`, 19,684 rows, estimated at 1.9 million, so PostgreSQL also compiles it with JIT). Wanted: look for the words first, then check the rights of what was found; and `jit = off`. The wiki shows its own hits at once and asks for the other forms afterwards.
**Interface:** allow `to_tsvector('simple', …)`, `plainto_tsquery`, `@@` and a `tsvector` column.

## 8. Render, files and other plugins

- **Export as PDF and Word**, and print: waits for `render`: the SDK has `render::document`, a.cloud 6496f3cd does not answer it yet. Markdown and HTML work today.
- **Text from files**, for the search inside attachments: waits for `extract`. The import from Word does not wait any more, the plugin reads such files itself.
- **Larger uploads:** a file for a plugin can have 64 MB (`MAX_UPLOAD_MEGABYTES`), while a stored file can have 256 MB. The export of a Confluence space with pictures is often larger. Wanted: the same limit for both, for a field that asks for it.
- **One archive over 256 MB:** the export of a space becomes several zip files then.
- **Files, tasks and events inside a page**: waits for `files` and for embedding between plugins.

## 9. Working on a page at the same time

**Missing:** shared editing with the cursors of others. The plugin keeps one draft per person, says who else has a draft, and refuses to overwrite a newer version without showing the changes.
**Interface:** a document session of the platform that `RichText` can join: `<RichText session={key}>`, with a stored snapshot the plugin reads when publishing.
**The rights of a session:** a wiki page is not a registered thing. Its rights come from its space and from its restrictions. So a session needs what notifications and search entries have already: `about` with several subjects, and the action asked for in each of them (`edit`). When one of them is lost, the session ends.
**Writing into a session from outside:** restoring a version and ticking an item change the published text. With a session open, the plugin must be able to bring that change into it.
**What the wiki has ready:** a version can have several authors, the history, the page, the overview and the notifications know it, and a discarded draft comes back for a day. All reading and writing of drafts goes through `src/drafts.rs`, and in the page through `page/shared/draft.ts`.
**What it needs from a session, in this order:** (1) the text as a document at the moment of publishing, read on the server; (2) who has written in it since a given moment; (3) a call to the plugin a few seconds after the last change and when the last person leaves, with the text; (4) replacing the text from outside; (5) an end of the session when a right is lost.
**The announced `guard(about, read, write)` with one right of every list** fits the wiki, `SCORECARD.md`, section 8, has the lists. Two questions are open: (1) **the owner of a page** keeps it whatever a restriction says. Can a list name a person beside rights, or should the wiki put the owner into every restriction? (2) **The lists change while people write,** when a page is restricted or moved. Does the platform ask the plugin again, or is there a call for it?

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
- **`#[table(index(a, b), index(a, c))]`** makes clippy warn about a "duplicated attribute" for every column named twice. The rules forbid `#[allow]`, so three warnings stay in the wiki. Wanted: a spelling clippy does not mistake for attributes.
- **`jit = off` for the queries of plugins.** PostgreSQL translates a query into machine code once it guesses a cost above 100,000. The guess is far too high for queries with `WITH RECURSIVE`: one that needs 5 ms took 500 ms on 13,000 pages. The wiki wrote its tree so that the guess is right, but every plugin can fall into it, and a plugin cannot change the setting.
- **`xtask` needs Rust 1.99.** With an older default toolchain the call in `CLAUDE.md` stops; `cargo +1.99 run` works.
- **The divider of the side column** has no name for screen readers.
- **An address that answers with `data`** gives a page "500" when it is opened by itself, without the call of a page. "Not found" would be right.
- **An icon for bringing something back** (a curved arrow), for versions, the trash and discarded drafts. The wiki uses the clock.

## 13. A page for people without an account

**Missing:** a plugin cannot declare a public address, although `acloud::pages::visitor()` and `Actor::is_anonymous` speak of one.
**A user notices:** a page cannot be sent to a customer. Confluence offers a link per page, for everyone on the internet or for everyone with an account, to read, comment or edit, and it can be taken back.
**Interface:** `#[get("/shared/{key}", public)]`, an attribute an administrator can forbid. The plugin checks the key; `Answer::file` works there; the page asks search engines to stay away.

## 14. Things

The news of 2026-12-23 asks for this. The wiki builds no bridges of its own to other apps.

**Kinds of things the wiki has**

| Kind | Named by | Who may see it |
| --- | --- | --- |
| Page | number of the page; the title may change | role in the space and every restriction above the page |
| Space | key of the space | role in the space |
| Task in a page | page and position | like the page |
| Comment | page and number of the comment | like the page |

A page is the one others will use most. Its rights come from several things at once, as with notifications and search entries. So a card must be asked for in the name of the person who looks, and a person without the right gets the same answer as for a thing that does not exist.

**What a card shows**

| Kind | Small, inside a line | Large |
| --- | --- | --- |
| Page | emoji, title | cover if there is one, title, space, status with its colour, the first two lines, who changed it last and when |
| Space | emoji, name | name, description, who looks after it, number of pages |
| Task | box, text | box to tick, text, person, day, title of the page |
| Comment | name, first words | person, time, text, title of the page, whether it is resolved |

**Buttons the wiki wants on things of others**

| On | Button | What happens |
| --- | --- | --- |
| Event | Write notes | a new page from the template for meetings, with title, day and people of the event; the page is tied to the event and both show each other |
| Mail, message in a chat | Make a page | a new draft with the text, sender and a link back |
| Issue, project | Write a page | a new page tied to the thing |
| File | Put into a page | choose a page; the file stands there as a card |
| Person | Pages by this person | the search with this author |
| Any thing | Pages about it | the list of pages that mention the thing |

**Buttons of others that would help on a page:** make an issue of a task or of marked words, send the page as a message, plan an event with those who are mentioned.

**Slots the pages offer**

| Name | What it is about | Where it stands | Size |
| --- | --- | --- | --- |
| `page.side` | page | in the side panel, a tab beside the comments | 360 to 480 wide, full height |
| `page.below` | page | under the text, above the labels, for things tied to it | full width, at most 320 high, then it scrolls |
| `page.block` | page, and the settings of the block | inside the text, where someone put it with the slash menu | width of the text, 80 to 600 high |
| `space.home` | space | on the home page of a space, beside the pages changed last | half the width, at most 320 high |
| `home` | the person | on the overview, below the own tasks | full width, at most 240 high |

`page.block` is the same as *What a list inside a page needs* in entry 3, seen from the other side: the wiki would fill it with its own lists and leave it open to others. An empty slot takes no room. On a phone all of them stand one below the other. What a slot shows is not part of the text, so export and search get a line of plain text from the app that fills it.
