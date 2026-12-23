# PDF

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
