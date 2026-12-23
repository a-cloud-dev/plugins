# Status

**Now:** the newest pair, SDK `8e4924b` and server `7d7c1397`. Both walks are answered: templates as pictures, time in words, why a folder is needed. The windows with a form work already without the correction of the frame, `ui/Form.tsx` needs no form; `tests/browser/windows.mjs` opens "Insert table" in all three apps in a frame with the same seal, by click and by Enter. The slower saving is out: 42 saves in 45 seconds were all taken. New in Word: Mailings, Draw, Speech, Accessibility, Protect; in Excel: watch window, views in the status bar.

**Next:** File, Options and the document inspector in Word; icons, equations and page layout view in Excel; pictures at 768 and of loading, error and empty.

**Waits for:** the folder of a recent file (CORE-REQUESTS 11).

**Questions:**

- A document opened directly takes 4.9 s at 20 Mbit/s without the engine kept, 3 s are allowed; from the start page 0.6 s. The rest is the size of the engine: may its fonts leave the wasm in the performance round? Taken as: not before, the number stands in the score card.
- Compare two documents is not possible while the engine reads the second one only from a path. Taken as: left out and named, no copy of the engine.
