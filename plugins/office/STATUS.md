# Status

**Now:** the round before the release (order of 03:03), version 0.4.8, server `4e3818f9`, SDK `711f257`.

- **1, worst lines:** done: lines and pages break as in the original with Calibri, Cambria, Arial, Times New Roman and Courier New, the fonts with the same widths come along and are fetched only when needed; a new German document lay on Letter, now A4. Spelling in German and English in all three programs, with red waves, F7 and an own dictionary per person. `core-fix/unsaved` was tried with open files of all three kinds; Office now goes on in the new edition by itself. Wide pictures fit a phone. Rich text keeps charts, groups and drawings as pictures in their place. Left as worse: spelling in languages other than German and English.
- **2, two people in a real browser:** done in documents, sheets, CSV files and presentations, at 1440 and with the second person on a phone at 375 in dark. Found and mended: a running show left its slide when others changed the file, Delete after a quick click took the wrong slide, keys after a tap on a cell were lost.
- **3 and 4, a fresh cloud and an update:** done. An empty cloud with only Office: the first screen says what to do, first file with its folder in two clicks, no word of a missing app. 0.4.4 over 0.3.0 with three files open and typed in: all 44 words and cells, own options and the list of files are there. Found: five open files block a browser over HTTP/1.1 (CORE-REQUESTS 20).
- **5, speed:** done (0.4.5, 0.4.6; numbers in part 4 of the score card). First page at 20 Mbit/s: documents 4.8 → 3.3 s (limit 3), workbooks 3.0 → 2.0, presentations 2.9; the rest is packing and the page of a.cloud (CORE-REQUESTS 21). Large files open faster and take keys at once; saving 20,000 rows still holds the keys for 0.4 s, inside the engine.
- **6, code:** done (0.4.7). What nobody used is gone and the type check now refuses it; what two or three programs did each for themselves (find and replace, pasting, sending a window, watching the scroll) is there once; no function above the limits.

**Waits for:** a join that says when it failed (CORE-REQUESTS 18); a word from the bar when rename or versions is done, opening the search from a surface, undo in one tap on a phone (13, 14, 16); the folder of a recent file (11).

**Next:** (0.4.8 brought the missing keys of Excel and Word and hides a hidden formula) the pieces of the score card still worse, small ones first.

**Questions:** the German word list is made from sources under CC BY-SA 4.0 and lies as a file of its own with its licence (`kit/office/licences/german.txt`), shown under licences. Answer taken: allowed, since only GPL and LGPL are excluded.
