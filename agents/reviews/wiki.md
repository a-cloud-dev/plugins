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
