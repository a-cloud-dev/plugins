# Wiki, 2026-12-25

**Now:** version 0.2.2 on the pair 4e3818f9 and 711f257. The round before the release is done, all six points:

1. **Worst lines:** each line that is still worse waits on the core (CR 3, 6, 8, 12, 13), checked again on 4e3818f9.
2. **Browser:** 19 screens and all dialogs of a page at 1440 and 375, light and dark; sharing, comments, excerpts and several pages by two people with the keys. Mended: Enter in the share dialog closed it and nothing was sent.
3. **Empty cloud:** only the wiki, no mail, no data. Mended: four things on the first screens, among them a home page that said "Nothing to show yet" above three pages.
4. **Update** from 0.1.0 with data: nothing lost, pages open for reading go on. **An open editor locks itself without a word** (CR 9, new): the words are kept, but nobody says that the page has to be loaded again. Every update hits everyone who is writing.
5. **Much data:** 13,000 pages, 101,000 versions, 55,000 comments, 300,000 visits: page 38 ms, search 67 to 101, saving 30. Nothing over 200. Numbers in the score card.
6. **Code:** one unused text removed, eight functions made private, no comments, all rules green.

**Tried for the platform:** `core-fix/unsaved` 0002 with two people holds; findings in its README. From it: a title typed during an update was lost, mended in 0.2.2.

**Next:** the lines that are only equal, most used first, after the release.
**Waits for:** `core-fix/unsaved` in a pair and a sign for unsent words (CR 9); PDF (CR 8); comments on pictures, columns (CR 3); a public page (CR 13).
**Questions:** none.
