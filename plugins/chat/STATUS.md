# Status of chat: round done
**Now:** 2026-12-25, version 0.3.7, **on 0.93.1** (SDK 8abe0cf, a.cloud 335dd94), with Calendar 3.8.0. All tests green, walked by two people. **Nothing broke.** `is_installed` is in: without Calendar the area is called "Meet"; our setting has its words. **Still open, CR 42:** an update does not wait for typing inside a `Surface`, five or six letters are lost (4 of 4 runs, and before this pair too); and two updates within seconds stop an open page, as the surface of the edition before answers 404.
**Still worse than Teams, honestly:**
1. **Calls have no picture and no sound**, so a meeting is only a page with names. No waiting room, no voicemail, no voice messages (CR 15). This is the largest gap.
2. A call rings only while a page of Chat is open and was clicked once; phones get no notice (after the release).
3. A meeting in the calendar has no link to join (CR 17).
4. No sending later: it needs a safety design that the owner sees first.
5. Ctrl with a digit belongs to the browser.
6. No GIFs, no translation, no mail to a channel, no handing over of a call.

**For the platform:** thank you for taking CR 42. **Speed with much data** is measured, section 4 of `SCORECARD.md`: pages 86 to 138 ms, a rare word 432 to 645 ms (CR 33). Of about 250 queries for one page 40 are ours; about half are `SELECT now() = statement_timestamp()` when a connection goes back to the pool.
**Next:** step 1 of Matrix on `app/chat-matrix`, now on 0.93.1 too, switch off, nothing of it here. Done there: the store for the keys, the recovery key, a lost device, the build for the browser; and **the keys run in the real surface**: two people in Chromium, loaded in 35 ms, a message sealed in 1 ms, nothing readable in any request (`tests/matrix/programs/surface.mjs`). Still in memory, as F is missing. Now: the page behind the switch, then the pictures for the owner.
**Waits for:** CR 15, 17, 38, 42; `acloud::caller()` in Calendar, then our name goes out of its calls. After the release: CR 33, 35, 37, notices to phones.
**Found on the way, mended in both branches:** the server still kept a readable draft of an encrypted chat, and took readable fields beside a sealed message.
**Licences:** what we ship as data stands in `README.md` with its source: all made for Chat, no foreign collection. **For the packer:** on `app/chat-matrix` the keys are a `.wasm` from a crate of its own, `sealed/Cargo.lock`, with 5 crates under MPL-2.0 and others under BSD, Zlib and Unicode-3.0. A collector that reads only our main `Cargo.lock` would miss them. **Questions:** can the packer be told of a second `Cargo.lock`?
