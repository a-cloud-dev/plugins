# Status

**Now:** server `73fdd82f`, SDK `ee75d9e`. **The one bar is in**: `FileBar` holds back, kind, undo, redo, name, state, comments, share and the menu; our own head and its search field are gone, the start page searches in the bar too. Pictures of an open file: `pictures/bar-1440-light.webp`, `pictures/bar-375-light.webp` (also 1024 and dark). Walked in a real a.cloud: typing, undo, a command, find in the file, share, rename, bring back a version, back. Since the review before: German text was called free of mistakes though no dictionary had read it, now the browser checks it text by text, in PowerPoint too (F7); handouts and notes pages as a PDF; arrows at the ends of the ribbon at 768 px; titles of charts written where they stand; months in PivotTables in the order of the year; axe finds nothing but four cell styles (score card 4).

**Next:** the rest of my own review; of the first ten things that disappoint (score card 5c) eight are mended, the other two wait for the platform.

**Waits for:** a word from the bar when rename or versions is done, opening the search from a surface, undo in one tap on a phone (CORE-REQUESTS 13, 14, 16); the folder of a recent file (11).

**Questions:**

- The new `Ribbon` cannot take our entries drawn from the open file (transitions, charts, cell styles) nor feed the command search; the wishes are in `CORE-REQUESTS.md`. Taken as: our own ribbon stays until then.
- A document opened directly takes 4.9 s at 20 Mbit/s without the engine kept, 3 s are allowed; from the start page 0.6 s. The rest is the size of the engine: may its fonts leave the wasm in the performance round? Taken as: not before, the number stands in the score card.
- Compare two documents is not possible while the engine reads the second one only from a path. Taken as: left out and named, no copy of the engine.
- There is no German dictionary under a licence that `deny.toml` allows: Hunspell's is GPL-2/3, another list LGPL-3. May one be shipped as a data file beside the engine? Taken as: no, the checker of the browser does it.
