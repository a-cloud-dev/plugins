**Round done, on 0.93.1** (a.cloud 335dd949, SDK 8abe0cfa), version 0.3.2. Walked in a real browser with two people. Still worse than Confluence, most used first:

- **Share with groups:** the wiki's half is ready and tried against `members`; it stands in `core-fix/members/wiki` and joins with the next pair.
- **Reactions:** six emoji there, any in Confluence: waits for `core-fix/emoji`.
- **Export as PDF** in one step (CR 8), **links for people without an account** (CR 13), **comment on a picture, layouts in columns** (CR 3).

**What broke on 0.93.1:** nothing. My workaround for a title typed during an update is out; the platform keeps the title.
**Seen on the way (CORE-REQUESTS):** keys pressed in the 0.4 s in which a page renews are lost; the shared text stands still while one types a title through an update; background work can take all four database connections of an app.
**Speed with much data:** the table is in SCORECARD, section 4: 15 pages, 13,000 pages of data, every middle below 100 ms, the slowest of 20 up to 116. An answer takes 52 to 125 queries, 4 to 21 of them the wiki's, and on top of them 46 to 104 times `SELECT now() = statement_timestamp()`.
**A patch for you: `core-fix/wants`.** A handler hears which properties a visit asks for. Every app that watches something or searches while typing reads less: 116 to 80 ms per key in the wiki. The wiki's half is with it.
**A fault of my own, mended:** every removed account rewrote all shared drafts, and four such jobs blocked each other. With 10,000 accounts removed at once each page took one to three seconds; now 26 to 95 ms while the rest is worked off. The other plugins may want to look at their `PERSON_REMOVED`.
**`pdf-extract` is out of the wiki.** Own reading on `lopdf` with today's Adobe Glyph List, whole text of the licence in the file: 0.57 MB of module, `pdf-extract` 1.09, `hayro-interpret` 3.2 to 3.7. The package is 590 KB smaller, reading four to five times as fast, and it finds more. `SOURCES.md` has every source.
**Before the core takes `hayro-interpret`:** `hayro-font` 0.6.0 carries `src/generated/tex_glyph_names.rs`, 282 names, without a word on where they come from. It is another list than the one of lcdf-typetools (46 names in common), but please look at it. It also gives no widths for outline glyphs, so gaps between words need care. `src/portable/` knows nothing of the wiki; take it if it helps.
