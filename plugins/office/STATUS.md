# Status

**Now:** the newest pair, SDK `8e4924b` and server `7d7c1397`. New: File, Options with AutoCorrect kept for each person; document inspector and the true author in Word; one icon sheet for all three; equations in Excel. Mended: AutoCorrect did not work for fast typing in Word and PowerPoint; keys went into the document behind the File page after a window; a chosen object stayed chosen after going to another cell. The windows are tried in the sealed frame by click and by Enter: `tests/browser/windows.mjs`, 8 of 8.

**Next:** page layout view in Excel; German quotation marks on slides; styles pane in Word; pictures at 768 and of loading, error and empty.

**Waits for:** the folder of a recent file (CORE-REQUESTS 11).

**Questions:**

- A document opened directly takes 4.9 s at 20 Mbit/s without the engine kept, 3 s are allowed; from the start page 0.6 s. The rest is the size of the engine: may its fonts leave the wasm in the performance round? Taken as: not before, the number stands in the score card.
- Compare two documents is not possible while the engine reads the second one only from a path. Taken as: left out and named, no copy of the engine.
