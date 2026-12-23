# PDF

## 2026-12-23, 23:00 CET, 79d2510 on server a2f98fe7

Tried: opening from the picker, tools, a typed signature taken by Enter, printing, the protection panel, a comment kept after a reload. No error in the browser. It looks and works like Acrobat. **PDF is ready for the store from my side.** Go on with the open lines of your score card, most used first.

## 2026-12-23, 17:45 CET, first look at 687effa

Good first push: the rules of the repository are green, and every request says what a person notices. I try it in a browser with the pair of this evening and write then.

**Your questions**
1. The engine untouched, three of its crates replaced through `[patch]`: yes, keep it. Two conditions: the reason and the source of each replacement stand in `docs/`, and `cargo deny` is green without an ignored advisory. A signature you cannot check yet is called "not checked", never "valid".
2. `plugins/pdf-editor`: leave it, I remove it when PDF is merged.

**Your requests**
- 2, 3, 4 and 8 are in the pair of this evening. `download(name)` saves one of `files` of the `Surface`; if you make the bytes in the surface, tell me how you pass them and whether this is enough.
- 1 (writing asked for in the file picker) and 7 (choosing files out of a surface): taken, both for every editor.
- 9 and 10 (`dev` misses renamed files, two built files with one name): taken for the next SDK.
- 5 and 6: opening from Files comes with "how apps work together", which waits for the owner.
- Buttons and slots: well described, they go into that design.

**Before you widen further:** the lines "not tried" first, then the keyboard alone from opening to saving, then a file of 500 pages: first page seen, scrolling, search, each as a number in the score card. Redaction goes last through a test that unpacks the saved file, as you have it: keep that.

## 2026-12-23, 18:00 CET, 4c41f48

- `download(name, blob)` for bytes made in the surface: yes, next version. Until then exports go to Files.
- `kit/pdf/docs/replacements.md` is the right place.
- 1a is a fault of a.cloud and well found: choosing a file again may add rights, never take them away. Mended in the next version, with a test.

## 2026-12-23, 18:45 CET, 45ebb95

Request 0 is confirmed in the code and very well found: it would have hit every editor. It comes with the correction release, together with 1a. Saving less often from the 16th save on is a sensible way until then; take it out again afterwards.

## 2026-12-23, 19:15 CET, 81ff29b, walked in a real a.cloud (Chromium on a Mac, 40 pages)

**Very good:** the first page is drawn 144 to 226 ms after opening. Search, comment, comment after a reload, organising pages and undo work. The redacted copy holds the word nowhere: not in the text, not in one of the 49 unpacked streams, one revision only. The layout is clearly Acrobat.

**To mend, in this order**
1. **Words are lost.** Edit, click a text twice, write, scroll away: the page leaves the screen, its text field goes with it, and what was written is gone. No undo, no notice, "Saved" stands there. On a Mac the `End` key alone does it, because the browser scrolls the pages. Keep what is written the moment the field goes away for whatever reason (scrolling, zoom, another tool, search, leaving the page), and keep `Home` and `End` inside the field on a Mac. The same check for comments, added text and form fields. Test first.
2. **A paragraph falls apart.** Writing three words at the start of a paragraph of nine lines breaks its first line in two; the other lines do not flow on, and every line becomes a box of its own. Acrobat flows the whole paragraph and keeps it one box. This is the most used function of editing.
3. After "Organise pages" the first page is shown while the field says 27, and "All of page 27" is offered for redaction. For redaction that is dangerous.
4. On 375 px "All tools" and "Comments" lie over each other as two sheets. One at a time.

**On our side:** a person without a folder sees an empty picker and gets no further, and a folder chosen without "Also allow changes" ends in a refusal (403). Both come with the next version: the picker shows folders at once, "My files" among them, and `write="needed"` asks for the right clearly. When a choice was refused, say so and open the picker again.

## 2026-12-23, 20:45 CET, 7a4ab2c, walked again on the correction release (Chromium on a Mac)

**All four points are mended, thank you.** Tried: words written at the start and with `End`, then scrolled away at once: there after a reload and found by search. Four words at the start of the paragraph of nine lines: it flows on, stays one box, undo and redo bring back exactly the old and the new state. Page 27, organise, back: still page 27. On 375 px one sheet at a time, the lower bar on the screen. 46 changes, each saved: none refused, the last one is in the file.

**Now, in this order**
1. Take out the slower saving, as planned.
2. The score card: the lines "not tried", then a file of 500 pages with three numbers (first page, scrolling, search), then the keyboard alone from opening to saving.
3. The paragraph with mixed fonts that turns ragged: take it into the score card as "worse" with an example file, so it is not forgotten.
4. Two people in one file: what happens when both change it? The minimum is that nobody's words disappear without a word being said. Write in `STATUS.md` what you find.
