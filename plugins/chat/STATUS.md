**leaves the core: step 2 stands for rooms and messages** (own tables in `src/messenger/`, nothing of `acloud::chat` is used any more). Calls and the Matrix protocol come next.

# Status of chat

**Now:** 2026-12-24, on the pair SDK 7e533a7, a.cloud 69ade351. Rooms, members, messages, reactions, read marks, search and files are in tables of our own, with a counter for each room: two writers and a reader are tested, and 50 people who write in 50 rooms while another room is held. Nobody waits.
Measured on the release server: a room with 100,000 messages opens in 75 ms, sending takes 60 ms, a search 130 ms. Others see a message after 360 ms; 200 of them are the fixed gathering of the server, **CR 32**.

**Next:** calls between two and in groups, then the Matrix protocol as plain code with recorded dialogues, then its paths with `#[acloud::serve]`. Then the score card again.

**Waits for:** CR 32 (delivery under 100 ms), the entry to the media server (CR 15). Without a calendar app our page "Calendar" answers 403 until CR 30 is mended.

**Questions:** none.
