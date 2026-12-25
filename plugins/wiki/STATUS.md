**Round done, on 0.93.1** (a.cloud 335dd949, SDK 8abe0cfa), version 0.3.1. Walked in a real browser with two people. Still worse than Confluence, most used first:

- **Share with groups:** the wiki's half is ready and tried against `members`; it stands in `core-fix/members/wiki` and joins with the next pair.
- **Reactions:** six emoji there, any in Confluence: waits for `core-fix/emoji`.
- **Export as PDF** in one step (CR 8), **links for people without an account** (CR 13), **comment on a picture, layouts in columns** (CR 3).

**What broke on 0.93.1:** nothing. My workaround for a title typed during an update is out; the platform keeps the title.
**Seen on the way (CORE-REQUESTS):** keys pressed in the 0.4 s in which a page renews are lost; the shared text stands still while one types a title through an update; background work can take all four database connections of an app.
**Speed with much data:** the table is in SCORECARD, section 4: 15 pages, 13,000 pages of data, every middle below 100 ms, the slowest of 20 up to 116. An answer takes 52 to 125 queries, 4 to 21 of them the wiki's, and on top of them 46 to 104 times `SELECT now() = statement_timestamp()`.
**A patch for you: `core-fix/wants`.** A handler hears which properties a visit asks for. Every app that watches something or searches while typing reads less: 116 to 80 ms per key in the wiki. The wiki's half is with it.
**A fault of my own, mended:** every removed account rewrote all shared drafts, and four such jobs blocked each other. With 10,000 accounts removed at once each page took one to three seconds; now 26 to 95 ms while the rest is worked off. The other plugins may want to look at their `PERSON_REMOVED`.
**Question, licences:** `SOURCES.md` names what the wiki ships. Its own data is its own. Open is `pdf-extract`, which finds words in PDF files: three crates of it bring no MIT text, so packing will fail, and one table comes in part from lcdf-typetools, whose code is GPL-2 or later; for the table itself Debian notes "unknown". My proposal: I read the PDF text myself on `lopdf`, with only the Adobe Glyph List, and all three go. May I, or does the PDF app offer it to others?
