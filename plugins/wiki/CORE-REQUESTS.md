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
- **The compact field does not look like a field.** Before the first click, `RichText onSave` is grey text without an edge (`Reading` in `RichField.tsx`). Wanted: the edge of a `TextField` around it when it is empty. The picture of the person stands beside it already and `mod+enter` sends. A `TextField multiline` has the edge, but no mentions and no formatting.
- **Very fast typing stops the page.** More than 200 messages in one second end the realm with "This app page stopped" (`flooding` in `remote/realm/realm.ts`). 318 keys at 4 ms each in a `RichText` are enough, at 8 ms they are not. People do not type like that, but programs that fill in text, dictation and tests do. The words are gone, because the plugin has no moment to keep them. Wanted: changes of one field are put together before they are sent, or the realm slows down and does not end.
- **Words that were not saved** are kept with `useRemember` now. It lives in the tab only and has one place per view. Wanted: a place that survives closing the tab, is emptied at sign-out and belongs to one person.
- **More blocks:** columns, an excerpt that other pages can show.
- **A comment on a picture.** `onComment` starts from words only. Wanted: the same button on a selected picture, with its `block` and an empty quote.
- **Pictures in an included page.** The `doc` of a block shows pictures only from `data:` addresses, so the wiki puts the name of the picture there. Wanted: the `images` of the text hold for the blocks in it, too.
- **More than 50 blocks to choose from.** `blocks` ends at 50 and has no search. The wiki offers the pages seen or changed last; any other page can only be linked. Wanted: `onBlocksearch`, like `onPagesearch`.
- **Settings of a block.** The report of tasks cannot be narrowed to a person or a day inside the text. Wanted: a button on the block that tells the app its key, so the app can change it.
- **Arrived and in use:** `mod+enter`, passages with `onComment`, app blocks, `onPagesearch`.

- **Internal links open in the same tab**, and headings have an address (`#heading`).

- **The link in an app block is too pale.** On the grey ground of the block axe finds too little contrast (`_childItem`, WCAG 1.4.3). It is the only finding on eleven pages at 1440 and 390.

## 4. The tree

`Tree` arrived and does nearly everything: levels, emoji, dragging, keys, loading on demand, and it opens the way to the current page. Left:

- **Moving on a touch screen.** Dragging needs a mouse.

## 5. Page layout

`Page width` and `TitleField` arrived. Left:

- **Moving a cover with the keys.** After "Move" the slider of `Banner` does not get the focus (`autoFocus` on a `div` in `ui/Banner.tsx`), so the arrow keys do nothing until one clicks into the picture. With the mouse it works. On a touch screen the tools of the cover are always there and hide a part of the picture; they could wait for a tap. Until then only covers with an uploaded picture have them, the drawn ones are changed in the menu of the page.
- **A card** as a tile that leads somewhere (icon, title, second line, `to`). The overview uses a `List` with one entry for each, which looks the same but is read out as six lists.
- **A notification to a group.** `Notification::send` takes people only, and the directory does not tell who is in a group. Sharing a page therefore ends at people. Wanted: `send` takes the `Grantee` that `directory::find` gives.
- **Two words after `[[` and `/`.** `ui/RichText/field/triggers.ts:5` ends the query at a space, so "[[Rope store" and "/blog posts" close the menu and stay in the text. Most titles have more than one word. Wanted: spaces are allowed as long as something is found.
- **A field to choose an emoji.** Reactions offer six, Confluence offers all of them; the emoji of a page and of a space is typed into a text field. Wanted: `EmojiPicker` with search in the language of the person, the last ones used first, and keys.
- **`Button` with `to` and an icon.**
- **A toast that leaves the title bar free.** With an open side panel it covers "Edit" and the menu for seconds.

## 7. Full text search in the plugin's own tables

**Missing:** `to_tsvector`, `@@` and `tsquery` are refused by the SQL gate. Operators on `jsonb` are not leakproof, so row security keeps PostgreSQL from using their index: with 10,000 pages a search took 6 seconds.
**Today:** the words of a page, one line per first letter, found by that letter. With 13,000 pages a search takes 30 to 85 ms, the most for a word that is on every page (`SCORECARD.md`), and the time still grows with the number of pages.
**`search::find` arrived** and helps in one case: when the own search finds fewer than ten pages, it adds other forms of the word. It cannot replace the own search. It has no filters (label, time, person, below a page), and it finds the beginning of a word only in titles, not in texts.
**It is slow:** 700 ms with 19,130 entries of one plugin, 7 times what an action may take. The query works out who may see every entry before it looks for the words (`marked`, 19,684 rows, estimated at 1.9 million, so PostgreSQL also compiles it with JIT). Wanted: look for the words first, then check the rights of what was found; and `jit = off`. The wiki shows its own hits at once and asks for the other forms afterwards.
**Interface:** allow `to_tsvector('simple', …)`, `plainto_tsquery`, `@@` and a `tsvector` column.

## 8. Render, files and other plugins

- **Export as PDF:** waits for `render`; `render::document` is in the SDK, the server f8849ccf was not seen to answer it. Until then the web page is printed as PDF in the browser. The Word file is made by the plugin itself.
- **Text from files:** done by the wiki itself, PDF included. The newer versions of `pdf-extract` and `lopdf` need random numbers, which `acloud-plugin build` refuses, so version 0.8.2 is in use.
- **Reading 1 MiB of a blob at once** fails on the server ("result exceed the value limit", the list and its frame are larger than `max_value_bytes`), and works in the test app. So a page with a file over 1 MB was lost in every export, and no test saw it. The wiki reads 512 KiB now. Wanted: the same limit in the test app, and a line in the guide, or `Blob::read` that splits by itself. Other plugins that read in pieces of 1 MiB have the same fault.
- **One archive over 256 MB:** the export of a space becomes several zip files then.
- **Files, tasks and events inside a page**: waits for `files` and for embedding between plugins.

## 9. Working on a page at the same time

**Arrived and in use:** `<RichText session>`, rooms with a guard, `clear`, the owner of a page by a thing of their own, a new guard while people write. It works well, also with 30 editors and after a restart. Left:

- **The last words of someone who leaves.** When the view goes away, the editor still stores the snapshot, but `change` no longer reaches the plugin, because its page is gone. Whoever opens the room next gets no `change` either, because the snapshot covers everything. So the plugin cannot get at these words until somebody types again. What a user notices: type, click on another page within two seconds, come back, press "Publish", and the wiki asks for one more letter. Wanted: `change` once after joining when `value` is behind the snapshot, or the stored state as a document on the server, such as `live().document()`. The second would also make the planned publishing complete.
- **Words typed without a connection are lost by loading the page again, without a warning.** In a room `change` comes only after the server has stored the snapshot. Until then the plugin knows nothing of the words: tried with the network off, the plugin got no event for 5 seconds of waiting, the status of the wiki went on saying "Saved", and after loading the page again the words were gone. Wanted: the unsent operations kept in the browser until they are sent, a question before the tab is closed, and an event or a sign in the editor that says "not sent yet". The wiki tells the time of the last save until then.
- **An editor opened while the plugin is updated stays empty.** `join` answers 409 when the page was loaded with the version before (`http/handlers/plugin_live.rs:177`), the error is thrown in the browser, and the person sees an empty text without a word, and "Publish" off. Loading again helps, but nobody says so. Wanted: the page loads itself again, or a line that tells it.
- **Save now.** Publishing needs the text at this moment. The plugin takes `session` away for a moment, because only leaving saves at once. If the echo of the last letter has not come back yet, leaving saves nothing (`applied < known` in `session.ts`), so the plugin locks the editor and waits 150 ms first. Wanted: `flush()` that answers when the text is stored.
- **Who typed.** Versions name their authors. The room knows whose operations it holds, the plugin does not. Today everybody who was present counts. Wanted: the people who wrote since a version of the room.
- **When the last person leaves.** The plugin has to ask every page to report every 45 seconds. Wanted: a call to the plugin, or the members in `live().read()`.

## 11. The assistant

- **Search by meaning** ("berth" finds "mooring").

## 12. Smaller things

- **`who_may` for an app's own things.** It asks for a right of the caller on the thing. Whoever runs a space sees a page that somebody else restricted, but may not ask who else sees it. The wiki falls back to the people named one by one; members of a named group are then unknown and cannot be told of the page by that person. Wanted: an answer for a thing of the app's own kind, the app decides who learns it.
- **`acloud-plugin dev`** says "this a.cloud offers wiki from another source" when the server answers "migration 1 differs from what was applied". The reason of the server would have shown the mistake at once.
- **Jobs cannot unregister a shared thing.** `Item::can` and `Item::unregister` ask for a person, so the nightly job that empties the trash leaves the restrictions of erased pages registered. `TestApp` allows it.
- **`#[table(index(a, b), index(a, c))]`** makes clippy warn about a "duplicated attribute" for every column named twice. The rules forbid `#[allow]`, so three warnings stay in the wiki. Wanted: a spelling clippy does not mistake for attributes.
- **`jit = off` for the queries of plugins.** PostgreSQL translates a query into machine code once it guesses a cost above 100,000. The guess is far too high for queries with `WITH RECURSIVE`: one that needs 5 ms took 500 ms on 13,000 pages. The wiki wrote its tree so that the guess is right, but every plugin can fall into it, and a plugin cannot change the setting.
- **`xtask` needs Rust 1.99.** With an older default toolchain the call in `CLAUDE.md` stops; `cargo +1.99 run` works.
- **The divider of the side column** has no name for screen readers.
- **An address that answers with `data`** gives a page "500" when it is opened by itself, without the call of a page. "Not found" would be right.
- **A second action while the first one runs** is answered with `visit: 'busy'` and dropped. Whoever ticks two tasks quickly loses the second. The wiki lets its own actions wait in a line and tries again (`page/shared/visits.ts`); every plugin needs that, so the host should keep them in a line. More than 20 visits in 10 seconds end the whole page, also with quick ticking.
- **The last step of `Crumbs`** is told as the current page (`aria-current`) and drawn dark (`ui/Crumbs.tsx`). Above a title it is the page above, not this one. Wanted: only a step without `to` is the current one.
- **The title line of a page cannot scroll away.** The rule of 2026-12-24, 09:00 wants it without line and surface and moving with the content. `ui/AppHeader.tsx` draws it with `border-b` and `bg-background`, `remote/host/shell.tsx` puts it above the part that scrolls, and a page without `AppHeader` gets the same bar from `ui/Page.tsx`. Only `fill` has none, and it has no padding and no readable width either. All 16 screens of the wiki use `AppHeader` or its tabs, so one change there mends them all; nothing in the wiki draws a bar.
- **The focus after a dialog that was opened from a menu** goes to the whole page, not back to the button of the menu. From a button it comes back.
- **The round button while one writes.** On a phone the main action floats over the text that is being written, where the main thing is "Publish". Without `NavAction` in the editor the side bar would jump on a wide screen. Wanted: `NavAction` that is only in the side bar, for one page.
- **The cursor stays in the search field** after an entry was chosen with Enter or the mouse and another page opened, so `e`, `w` and the other keys of that page write into the field. After Enter on a word it leaves on a phone only.
- **Commands before a word is typed.** `search.commands` show only once a part of their name is typed, so nobody learns that they are there.
- **`meta` in a narrow column.** In the side column of a page (288 pixels) `meta` moves below the text although there is room beside it, also with `oneLine`, and the row has no space below it. The favourites on the overview go without a time for that.
- **An empty second line.** When every mark of a row has `hideOnNarrow`, the row still keeps the height of the second line on a phone (`stacks` in `ui/List.tsx` counts marks that are hidden). With `oneLine` it goes away; the wiki uses both.
- **`ListItem` with something below it**, as `below` of the row in the kit has it: a question before deleting belongs to its row, not to the top of a long list. The wiki splits the list in two there, which costs the round corners in between.
- **An icon for bringing something back** (a curved arrow), for versions, the trash and discarded drafts. The wiki uses the clock.
- **`NavItem` leads only into the own app.** An address on the web, or a page of another app, gives an entry that is not drawn, without a word. Wanted for the shortcuts of a space: `to` with an `https` address, opened in a new tab and marked as leading out.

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

`page.block` is an app block, seen from the other side: the wiki fills it with its own lists today and would leave it open to others. An empty slot takes no room. On a phone all of them stand one below the other. What a slot shows is not part of the text, so export and search get a line of plain text from the app that fills it.
