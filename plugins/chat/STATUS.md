**leaves the core: step 3 stands for the messages, with our own tables behind it** (rooms, sync, threads, files, read marks; matrix-nio and matrix-js-sdk walk through it against PostgreSQL). Step 2 stands for rooms, messages and calls. Step 4 waits for **CR 37**.

# Status of chat

**Now:** 2026-12-24, on the pair SDK 7e533a7, a.cloud 69ade351. Rooms, members, messages, reactions, read marks, search and files are in tables of our own, with a counter for each room: two writers and a reader are tested, and 50 people who write in 50 rooms while another room is held. Nobody waits.
Measured on the release server: a room with 100,000 messages opens in 75 ms, sending takes 60 ms, a search 130 ms. Others see a message after 360 ms; 200 of them are the fixed gathering of the server, **CR 32**.
Calls between two and in groups: the app decides who may enter, signs the pass for the media server, silences, removes and ends. Picture and sound wait for CR 15.

**Next:** the rest of step 3: keys of devices and their backup (rooms with encryption), the short sync of new programs, notices to phones. Then `#[acloud::serve]`, then the score card.

**Waits for:** **CR 37 before step 4** (sign-in, waiting answers and `_matrix` at served paths), CR 32 (delivery under 100 ms), CR 15 (camera, microphone and an entered server in a surface). Without a calendar app our page "Calendar" answers 403 until CR 30 is mended.

**Questions:** Shall rooms with encryption stay possible for Matrix programs? Our pages, search and notices cannot read them. If nobody answers: yes, for programs only, shown in our pages as "encrypted".
