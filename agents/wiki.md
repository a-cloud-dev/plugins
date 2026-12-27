# Wiki, measured against Confluence
1. **From the kit instead of by hand:** `PeoplePicker` → `PeopleField`; questions inside the page → the dialog that asks; comments, reactions with the emoji picker, attached files, the bar for chosen rows, labels.
2. **Two finished halves come in, each as a hand-over of its own:** a handler reads only what a visit asks for (`pages::wants` of the SDK), and a page shared with a group. The lead puts both patches on the branch `lead/wiki-halves`.
3. **Then the look:** a page to read (width, headings, contents at the side), writing (menu of `/`, bar, tables, pictures), the tree, start page of a space, search, history. The empty wiki. Phone: read, find, comment.
4. **Flows of every day:** write a page with a picture and a table, find one, comment on a sentence, restore yesterday's version, share.
Leave: export as PDF in one step, links for people without an account, layouts in columns.
On Linux `./build.sh test wiki` took 12.5 minutes and a build 2.8: run single tests while working.

- **Reactions take any sign:** the server accepts any short text (up to 64 characters), no longer only its six; the page uses `Reactions` of the kit (level 112, in the main of a.cloud after the next batch; until then leave the old part as it is).
