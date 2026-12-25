**Round done, on 0.93.1** (a.cloud 335dd949, SDK 8abe0cfa), version 0.3.0. Walked in a real browser with two people. Still worse than Confluence, most used first:

- **Share with groups:** the wiki's half is ready and tried against `members`; it stands in `core-fix/members/wiki` and joins with the next pair.
- **Reactions:** six emoji there, any in Confluence: waits for `core-fix/emoji`.
- **Export as PDF** in one step (CR 8), **links for people without an account** (CR 13), **comment on a picture, layouts in columns** (CR 3).

**What broke on 0.93.1:** nothing. My workaround for a title typed during an update is out; the platform keeps the title.
**Seen on the way (CORE-REQUESTS):** keys pressed in the 0.4 s in which a page renews are lost; the shared text stands still while one types a title through an update; background work can take all four database connections of an app.
**New:** shortcuts of a space lead to the web (`nav-out`).
**A fault of my own, mended:** every removed account rewrote all shared drafts, and four such jobs blocked each other. With 10,000 accounts removed at once each page took one to three seconds; now 26 to 95 ms while the rest is worked off. The other plugins may want to look at their `PERSON_REMOVED`.
**Questions:** none.
