# Status: round done. Still worse than the original: spelling in languages with no free list (Italian, Swedish and others); rich text a little.

**Now:** version 0.5.5, **on 0.93.1** (server `335dd949`, SDK `8abe0cfa`), walked with two people in all three kinds: nothing broke by the pair.

- **Answer, Ubuntu Light:** yes, it was inside, byte for byte, in the module for slides only (`deckcraft-fonts` takes it from `epaint_default_fonts`; documents and sheets never had it). Gone in 0.5.5: `kit/office/resort` stands in for that package with Inter, which ships anyway. No byte of it is left, its licence left the notices and `cargo deny`.
- **Licences:** no package without a text any more; `kit/office/licences/data.toml` names all data, and the script fails on a file not named.
- **Walk through an update (0.5.3):** three faults of our own, mended: a letter on its way at that moment held saving up for good, a slide lost its caret, keys typed while a file opens were lost. Left for the core: 0.21 s without a frame (CORE-REQUESTS 22).
- **Speed with much data (0.5.4):** the table is in part 4 of the score card. 10,300 recent files: answer 46 to 71 ms, start page shown in 0.5 s. Found and mended: the search of the start page knew only the last 100 files.
- **Before that:** 0.5.2 taps beside the grips of a cell, spelling of headers and footers in sheets; 0.5.1 rich text; 0.5.0 spelling in six more languages.
- **Over the limit:** first page of a document at 20 Mbit/s 3.3 s (limit 3), the rest is packing and the page of a.cloud (CORE-REQUESTS 21); saving 20,000 rows holds the keys 0.4 s, inside the engine.

**Waits for:** a join that says when it failed (CORE-REQUESTS 18); a word from the bar when rename or versions is done, opening the search from a surface, undo in one tap on a phone (13, 14, 16); the folder of a recent file (11); one line per browser for live rooms (20).

**Next:** pictures and own boxes on notes pages go when a presentation is saved, which is said before the first save: keep them. Then the small gaps noted in the score card, most used first. **Questions:** none.
