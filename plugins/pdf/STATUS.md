# Status

**Now:** on the pair server `73fdd82f`, SDK `ee75d9e` (0.83.0). All 16 windows walked on it with the keyboard and with clicks, axe finds nothing of ours.

**The one bar is in.** `Title.tsx` with its two rows is gone: back, undo, tools, name, saved, search, print, download, versions and share stand in the `FileBar`, the list gives its search to the bar. At [1440](../../kit/pdf/docs/pictures/bar-1440.webp) and [375](../../kit/pdf/docs/pictures/bar-375.webp). Words searched in the bar open the list of hits in the document; its field stays there to go on from hit to hit.

**New: accessibility.** The full check with 32 points, mended where they are listed: marking up headings and paragraphs, language, title, Tab order, form fields, descriptions of pictures. 500 pages are checked in 0.8 s. **Also new: PDF/A** in the export, judged by veraPDF; standard fonts that an old file only names are put in; what is in the way is named instead of a file with a false label.

**New: raised and lowered signs** (m², H₂O) stay where they are when the line is changed. **Justified paragraphs with several fonts** stay even and in one piece. Found on the way and mended: in files from LibreOffice and browsers a second change could write rows over each other. **Header and watermark** remember the settings used last.

**Two people in one file:** the first one to save wins; the other is told at once and keeps everything as a copy with one click. Not there: putting both changes together, and seeing that someone else has the file open.

**Next:** the line under a link moves along with its words, table cells stay apart, a longer list entry pushes the next one down; then the known gaps; full screen waits for `CORE-REQUESTS.md` 2. `Ribbon` is not taken: the tools of today's Acrobat stand at the left, not in a ribbon. Known gaps: reading text in scans, checking certificates, PDF/X, mentions in comments (`CORE-REQUESTS.md` 3).

**Question: reading text in scans.** The engine's own recogniser reads no ä, ö, ü, ß, and its models are CC-BY-SA. My proposal: Tesseract as wasm with German and English (Apache-2.0), some 10 MB more in the package, loaded only when someone asks for it. May I?
