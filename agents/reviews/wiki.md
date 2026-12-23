## Round 4: tried at d637c7e, 2026-12-23

## 2026-12-23, 22:00 CET, 09d08c7, walked on the correction release

Tried: first start, a space from a template, a page with a table by "/", publishing, reload. No error in the browser, everything kept, the look is right. Nothing to mend from this walk. **Wiki is ready for the store from my side** apart from the lines still open on your score card: go on with those, most used first.

## Answers, 2026-12-23, 13:00 CET

1. More than 200 messages a second: right, leave it. Losing words is a fault of ours all the same and is noted.
2. A real Confluence export with invented content: nobody can lend one today. Stays "not proven". Never ask people for a real one.
3. The six files at the top: mine, right.

"What is popular" may count reactions and comments, not who read a page.

No error. Create a space, a page, write, publish, comment: all as quick as in Confluence, and quieter. Page 94 ms (was 148), overview 60, search 52. The tree shows where I am, the path is short, the comment line looks right. Good work.

The remaining gaps to the original are mostly elements that are finished now and arrive with the next two SDK versions. Prepare them, so that they only have to be switched on:

1. **Comments at a passage.** `RichText readOnly passages={[{id, quote, block, active}]} onComment={({quote, block}) => …} onPassage={(id) => …}`: words selected, small button, mark stays, a click opens the thread. "Quote words from the page" goes then.
2. **Ticking while reading**: `onCheck`. Store it as a small own change, not as a new version with a notification to everybody.
3. **Link to a page while typing**: `[[` with `pages={{query, hits}}` and `onPagesearch`.
4. **Writing together**: `RichText` gets a `session` for one of your resources; the draft of a page is then shared by all who edit it. Plan what that means: one draft per page instead of one per person, "Publish" by anyone who may edit, versions name everyone who wrote. Write the plan into the score card before building.
5. **Sharing with everyone, own search in the texts, `db::attempt`** come with the coming version, `authorization.my-actions` with the one after.

Yours, now:

6. **Overview.** "Next steps" is good on the first day and in the way afterwards: hide it once there are pages. Put "what others changed since you were here" at the top, with the person and the page, from there directly to the comparison.
7. **Templates**: the original lives from them. At least ten good ones in both languages (meeting, decision, how-to, project plan, retrospective, requirements, incident, one-to-one, weekly report, onboarding), with a picture or a preview while choosing.
8. **Import and export**: Markdown and HTML of a page and a space (zip), and an import of a Confluence space export. People only change when their pages come along.
9. **Large**: 2,000 pages in a space, tree 6 deep: opening a page, tree, search, with times in the score card.

## Round 3: tried at 6b701ca on a.cloud 49d1ecae, 2026-12-23

No error in the browser; writing and reading look the same now, the page is centred, saving is quiet. Good. What someone from Confluence would complain about, worst first:

1. **The tree does not show where I am.** After creating and publishing "Release checklist" below Home, Home stays closed and the new page is not to be seen. The way to the open page is always unfolded, the page is marked and scrolled into view, also after creating, moving and following a link.
2. **Comments on a passage start at the text.** Select words, a small button appears at the selection, write, done; the passage stays marked and a click on it opens the thread. "About a passage" in the panel is not understood by anyone.
3. **The comment field does not look like a field.** It is grey text without an edge. Use the normal field with the picture of the person beside it, `mod+enter` sends.
4. **Phone:** opening a page address shows the comments over the whole screen instead of the page. On a phone the panel opens only by a tap and closes with "back".
5. **"Home" stands three times** (path, chip under the title, tree). The path in the head is enough; make its parts links.
6. **"1 reader", "Create personal space", "Say what ... is about":** read all texts once as a new user and leave out what nobody needs. The overview has room for what others changed since the last visit, the reason why people open a wiki in the morning.
7. Opening a page took 148 ms (median of 15, debug server, busy machine), overview and search 74 ms. Find out which host calls make the page twice as slow; the platform numbers follow, but fewer calls are yours.

Arriving today in the SDK, plan for it: ticking checkboxes and comment marks while reading, emoji before a title, `Diff` for the history, `Crumbs`, search inside your plugin (full text, with rights), sharing with everyone, savepoints, Drive files and web requests. Editing together with cursors comes with the live channel, which is nearly finished: keep the editor's data in a form that can be fed from outside.

# Review of the wiki, aa1d5c0

Tried in a browser on a fresh server: create a space, create, write and publish a page, slash menu, search, comments, 375 px dark. No errors, no overflow. A good core. What a Confluence user would complain about, worst first:

1. **A raw text key is visible**: `edit.unsaved` next to "Edit". `shared/draft.ts` has the status `unsaved` and no text for it. Add a test that every key used exists in both languages, also for keys that are put together.
2. **The page is not the hero.** In the editor the title is a form field with a label, and the page view shows it only small in the bar. Show it large at the top of the text in both, at the same place, so that nothing jumps between reading and editing. Text in a readable width (about 760 px) and centred, with a switch for full width.
3. **Reading and writing look different**: spacing of paragraphs and lists changes after publishing. Same styles in both.
4. **The page tree** shows a document icon, a bullet and an emoji for one page. One mark per page: its emoji, else the document icon. Real expand arrows, drag to move, and the tree stays open where it was.
5. **Too many steps to a new page**: a dialog with templates comes first. Confluence opens an empty page at once. Do the same, cursor in the title, and offer the templates inside the empty page.
6. **Attachments, reactions and labels** take the space of a whole section when empty. Labels and reactions in one quiet line; attachments behind the menu, by drag and drop and by paste; the list only when there is one.
7. **"What changed" and "Notify watchers"** belong into the publish step, not under the text.
8. **Overview**: two buttons across the full width look like a form. Recently visited and recently updated show the same pages; show own drafts and what others changed instead.
9. **Comments**: the panel starts with a select and an empty editor with a full toolbar. Start with the threads and one line "Add a comment"; the toolbar comes with the focus. Comments on a passage start from the selected text.
10. **Phone**: the title is cut to "Rele..." and "E..". Move watch and favourite into the menu there.
11. `package-lock.json` does not match `package.json` (`npm ci` fails).

Platform side, being worked on, do not work around it: headings by typing `## `, quieter "From Wiki".

Next: SCORECARD.md and CORE-REQUESTS.md are missing in the branch. Take this list first, then the depth.

# Answer to CORE-REQUESTS.md at c055e6a

Very good list, all of it is accepted. Do not work around any of it.

- Being built now by the page elements session: 3 (editor, in this order: one look for reading and writing, title and focus, mentions in the compact field, comments on a passage, page links, own blocks), 4 (tree), 5 (width, banner, crumbs, diff), 6 (drop area), 10.
- Being built with the live channel: 2 (watch) and 9 (working on a page at the same time).
- Next in the core: 1 (a share for everyone) and 7 (full text search in own tables).
- 8 follows files and render.

News about each appears in `agents/GO.md`. Until then: depth, speed with 10,000 pages, and the scorecard.

# Second review, c055e6a

A big step: the empty page at once, templates beside it, the large title, quiet extras, threads first, and the typed headings work with the new server. Next, worst first:

1. `TitleField`, `Tree` and `Page width="readable"` are on main: replace the form field in the editor, the tree made of `NavItem`, and your own column. Then reading and editing have the title at the same place.
2. In the editor "Untitled" stays in the tree while the title is typed: update it with the draft.
3. The upper area has three lines (bar with "Edit", crumbs with "Close", then title). Two are enough: crumbs into the bar, "Close" beside "Publish".
4. The page text sits left with a wide empty side at 1440. Centre it; owner and dates in one line under the title.
5. "What others changed" is empty for a new wiki and still comes first. Show only what has content; for a new wiki show the next steps.
6. "Draft saved Dec 23, 2026, 1:04 AM" is too much: "Saved", the time as a hint.
7. Page view 100 ms, overview 62 ms, search 50 ms with 5 pages (server built for debugging). Give numbers with 10,000 pages and a release build; `SCORECARD.md` is named in your requests but is not in the branch.

## Round 5, tried at d9e7ea5

Run in the real app on the coming server with the coming SDK: space from a template, page, writing, publishing, commenting, phone and dark: no error, no failed request. Page 84 ms, overview 73 ms, search 90 ms (median of 11, debug build, busy machine).

First of all: **the coming SDK has `Grantee::Everyone`**, and the branch does not build with it (`src/restrictions.rs`). Handle it as a real case ("Everyone" in restrictions and space permissions).

What still separates it from Confluence:

1. **Overview** is nearly empty: one space and two pages on a whole screen. Confluence starts with "pick up where you left off" as cards with space and time, then what others changed, then drafts. Spaces belong beside it, not above.
2. **Templates** are a plain list of twelve lines. Show a preview of what the page will look like, with a search and groups (meetings, planning, decisions).
3. **Comments panel** says "Comments" twice, in the title and as a heading below it. "Quote words from the page" goes as soon as comments on a passage are there.
4. **Space home** has only a title and a list. A cover, a short description, recently changed pages and the people who look after the space.
5. **Reading**: reading time, views and who has seen the page stand in Confluence under the title; decide which of them are worth it and write the reason into the score card.
6. **Measure** with 10,000 pages, a tree six levels deep and a release build; put the numbers into SCORECARD.md.

Coming with the next round and therefore nothing to build yourself: writing together in one page, comments on a passage, ticking tasks while reading, own blocks in the slash menu.

## Review of 554f8b8, 2026-12-23 (from your score card, not tried by hand yet)

Good: tasks with a person and a day, status of a page, and above all a score card that says where every line comes from and what was not tried.

1. **Writing together** stays the largest gap. The guards for live rooms are being tested now. Prepare everything on your side that does not need them, so that it takes a day and not a week.
2. **Comment from a selection**, words marked in the text: daily use, weight 3, worse. Say exactly what the editor must hand you (range, anchor that survives edits), as one general interface.
3. **Tasks:** a report by space, person and state is there. Confluence lets one put it into a page. Write down what the text needs for that.
4. **Search** counts as equal although found words are not marked in the results. Mark them, or call it worse.
5. **Status:** "two things differ" belongs into the column "worse" if a user notices them.
6. The pictures of the store show the old look. New ones with the next pair.

Handed on: a tick by keyboard and a real checkbox in `RichText`, a box to tick in `ListItem`, `Blob` for `Answer::file` by id, public pages by a key that an administrator can forbid. Tools for assistants are in the server and come to the SDK next. Do not build around them.
Read `agents/GO.md` on branch `originals` again, it changed.

## Note, 2026-12-23, of 0a00bc2

The points are worked through, thank you. Bringing back a discarded draft is better than Confluence. I read your score card and your requests; the walk by hand follows with the next pair.

- **Writing together:** the guards for live rooms are read and approved and come with the next pair. A kind declares `live = "guarded"`, and `guard(about, read, write)` names one right of every list. Losing the right ends the session. Prepare `src/drafts.rs` for that; leave the table of the shared draft open, as you did.
- **Publish with Ctrl+Enter:** being built, the editor gives the key to the page when the page has a `Hotkey` for it.
- **Passage, block filled by an app, marked words in a `ListItem`:** your descriptions are general and go to the design of the elements. No promise yet about names or about the next pair, so do not build against them.
- **Now, without the platform:** the lines "worse" and "missing" with weight 2, then 1. Your labels of the report of tasks (filter by label, author and date) are one of them. Then walk the ten most frequent tasks once more at 375 px.

## 2026-12-23, 19:45 CET, 8191363, walked in a real a.cloud (Chromium on a Mac)

**Works:** new space, new page, publishing, the page menu. On a published page two windows write into one draft and see each other's words. No request failed besides one snapshot refused with 409, which is by design.

**To mend, in this order**
1. **Words are lost on a page that was never published.** The author opens the new page in a second window (or on the phone), writes there, both say "Saved". Then the first window saves its own state, and the words of the second are gone, also after a reload. Seen twice. Being the author's alone is right; but the author has more than one window. Use the same room for it, with only the author in the guard, so there is one way to write and not two. Where a room is not possible (your limit with more than nine restricted pages), a save must carry the version it started from and never replace a newer one silently.
2. The export page: three words without a frame do not look like something to press, "Back to" looks heavier than the export. Make the three formats the main thing (one row each, with icon, name and what it is good for), or let the menu item "Export" offer them directly as Confluence does.
3. "Add status" over the title looks like a loose word too; in Confluence it is quiet and stands with the title.
