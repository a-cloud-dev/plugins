# Status

**Now:** on the pair server `73fdd82f`, SDK `ee75d9e` (0.83.0). All 16 windows walked on it with the keyboard and with clicks, axe finds nothing of ours.

**New: text in scans is recognised**, German and English, with Tesseract as wasm and the models of `tessdata_fast` 4.1.0 (8.6 MB, loaded with the first click on "Recognise text"). Everything stays in the browser, three pages are read at once; it can be stopped, what was read stays. **Your question:** a full A4 page (300 words) alone takes 3 to 4.7 s with loading the reader, twelve pages 16 s, so 1.3 s a page. Right words, German / English: scan at 300 dpi 100 % / 100 %, 150 dpi, leaning by 1.2° with noise 100 % / 100 %, 100 dpi, leaning by 2° with shadow and heavy noise about 81 % / 88 %, in 5 to 7.7 s. The last was 29 s and 38 % before; shadow and noise are now cleaned and leaning pages set straight. Measured with one invented letter for each language in one typeface, no paper. A search without a hit on such a page offers it. At [1440](../../kit/pdf/docs/pictures/scan-1440.webp) and [375](../../kit/pdf/docs/pictures/scan-375-dark.webp).

**The one bar is in.** `Title.tsx` with its two rows is gone: back, undo, tools, name, saved, search, print, download, versions and share stand in the `FileBar`, the list gives its search to the bar. At [1440](../../kit/pdf/docs/pictures/bar-1440.webp) and [375](../../kit/pdf/docs/pictures/bar-375.webp).

**Accessibility.** The full check with 32 points, mended where they are listed: marking up headings and paragraphs, language, title, Tab order, form fields, descriptions of pictures. 500 pages are checked in 0.8 s. **Also new: PDF/A** in the export, judged by veraPDF; standard fonts that an old file only names are put in; what is in the way is named instead of a file with a false label.

**New: cells of a table are changed one by one**, their neighbours stay, and a longer text wraps within its column. **A longer list entry pushes the next ones down.** **A link goes along with its words**, with its line and the place to click. **Raised and lowered signs** (m², H₂O) stay where they are. **Justified paragraphs with several fonts** stay even and in one piece. Found on the way and mended: in files from LibreOffice and browsers a second change could write rows over each other. **Header and watermark** remember the settings used last.

**New: two people write in one file at once.** What one saves is with the other about 2 s later, and both changes stay, also when pages were moved meanwhile. Only the same sentence changed by both is a clash, then the copy is offered as before. Faces show who is there; whoever closes the window stays too long, that is the core (`CORE-REQUESTS.md` 11).

**Next:** a row of a table that grows with its text; now a cell wraps only when its row has room. Full screen waits for `CORE-REQUESTS.md` 2. Known gaps: checking certificates, PDF/X, mentions in comments (`CORE-REQUESTS.md` 3).
