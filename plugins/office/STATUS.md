# Status

**Now:** server `f8849ccf`, SDK `b8509db`. The detour for windows is out, they are real forms again; all 140 were opened and confirmed by Enter and by click. Enter in Find jumps to the hit at once, in all three apps. New: Options with AutoCorrect for each person, document inspector, one icon sheet, equations in Excel, German quotation marks. Mended: AutoCorrect with fast typing, a window that stayed open without a word when a field was empty, a file that could not be loaded was called damaged, the colours of a window opened hidden behind it. Since then: the styles pane in Word, the page layout view in Excel; ninety quick arrow keys in Excel no longer raise a message; strangers, taken rights, read only and removed persons are tried on every address (`tests/rights.rs`); new pictures and texts of the listing; Export saves to the device too; a CSV file is changed without harm to the fields nobody touched, in German and English; text is written in the shape itself in Excel; Export of a changed CSV writes the same bytes as saving; months in PivotTables stand in the order of the year; titles of charts are written where they stand; axe finds nothing in ribbon, menus, panes and windows but four cell styles (score card 4). F7 in Word and PowerPoint: German text was called free of mistakes though no dictionary had read it; now the pane says so and lets the browser check it, text by text. The two faults of 02:45: no blob is read in our code; saving and export go by `call`, only two quick pins on the start page lose the second, that waits for the platform.

**Next:** the rest of my own review, then `FileBar` when it is out (our bar stands in one file, `surface/ui/Head.tsx`); the first ten things that disappoint are in the score card (5c), eight are mended, the other two wait for the platform.

**Waits for:** the folder of a recent file (CORE-REQUESTS 11).

**Questions:**

- The new `Ribbon` cannot take our entries drawn from the open file (transitions, charts, cell styles) nor feed the command search; the wishes are in `CORE-REQUESTS.md`. Taken as: our own ribbon stays until then.
- A document opened directly takes 4.9 s at 20 Mbit/s without the engine kept, 3 s are allowed; from the start page 0.6 s. The rest is the size of the engine: may its fonts leave the wasm in the performance round? Taken as: not before, the number stands in the score card.
- Compare two documents is not possible while the engine reads the second one only from a path. Taken as: left out and named, no copy of the engine.
- There is no German dictionary under a licence that `deny.toml` allows: Hunspell's is GPL-2/3, another list LGPL-3. May one be shipped as a data file beside the engine? Taken as: no, the checker of the browser does it.
