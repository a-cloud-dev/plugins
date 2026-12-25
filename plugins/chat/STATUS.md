# Status of chat: round done
**Now:** 2026-12-25, version 0.3.6 on the pair SDK 711f257 (0.92.0), a.cloud 4e3818f9. Tried in the browser by two people, on a fresh cloud and through an update.
**Still worse than Teams, honestly:**
1. **Calls have no picture and no sound**, so a meeting is only a page with names. No waiting room, no voicemail, no voice messages (CR 15). This is the largest gap.
2. A call rings only while a page of Chat is open and was clicked once; phones get no notice (after the release).
3. A meeting in the calendar has no link to join (CR 17).
4. No sending later: it needs a safety design that the owner sees first.
5. Ctrl with a digit belongs to the browser.
6. No GIFs, no translation, no mail to a channel, no handing over of a call.

**For the platform:** `core-fix/bell`, now with a second patch: after an update a page began with old data, and Chat wrote an old draft over a newer one. `core-fix/installed`, for a.cloud and the SDK. All patches of the others run together with Chat in a real a.cloud, notes are in their READMEs.
**Next:** step 1 of Matrix on `app/chat-matrix`, switch off, nothing of it here. Stands there: the store for the keys, broken at every single write in the test (nothing lost, no key used twice); keys only for signed devices; recovery key and lost device; all of it built for the browser (0.69 MB sent), and it talks to matrix-js-sdk over our own server. Your changes are in `docs/matrix.md`. Now: the page behind the switch, then pictures for the owner.
**Waits for:** CR 15, 17, 38; the pair 0.93.0 (then `acloud-plugin add calendar` again, 39, and `is_installed`). After the release: CR 33, 35, 37, notices to phones.
**Found on the way, mended in both branches:** the server still kept a readable draft of an encrypted chat, and took readable fields beside a sealed message.
**Questions:** none. The `.wasm` is built as you said: `sealed/build.sh`, versions pinned, the same sums from another folder, and a test fails when it is missing or older than its sources. `core-fix/bell` 0002 takes the place of `bell-update`, both READMEs say so.
