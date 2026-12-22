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
