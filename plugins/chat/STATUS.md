**leaves the core: step 3 stands, with our own tables behind it** (rooms, both kinds of sync, threads, files, read marks, encrypted rooms, keys, backup; matrix-nio and matrix-js-sdk walk through it against PostgreSQL). Step 2 stands for rooms, messages and calls. Step 4 comes after the release (CR 37).

# Status of chat
**Now:** 2026-12-25, version 0.3.0 on the pair SDK 711f257 (0.92.0), a.cloud 4e3818f9; nothing of `acloud::chat` or `acloud::calls` is used. The round before the release:
1. **Worst lines:** done as far as it lies with us. Files have folders and pages, presence sets itself. Still worse: calls without picture and sound (CR 15), no link in a calendar entry (CR 17), Ctrl with a digit belongs to the browser.
2. **Browser, two people:** folders, presence and the areas on the left walked wide and on a phone; the rest is open.
3. **Fresh cloud**, 4. **update**, 5. **speed with much data**, 6. **code:** open.

`onPress` of `NavItem` works in a real browser, the way back too: from Chat to Teams the surface stays, 115 ms instead of 245.
**Next:** 5, 3, 4, 2, 6.
**Waits for:** CR 15 (camera, microphone and an entered server in a surface), CR 17, CR 38 (six small things on a phone and with a call). After the release: CR 37, notices to phones, CR 35.
**Questions:** none. The description of the calendar is of its 88fd3b9; with the one pair for all I run `acloud-plugin add calendar` again (39).
