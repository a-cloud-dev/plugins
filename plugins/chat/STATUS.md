**leaves the core: step 2 stands for rooms and messages** (own tables in `src/messenger/`, nothing of `acloud::chat` is used any more). Calls and the Matrix protocol come next.

# Status of chat

**Now:** 2026-12-24, on the pair SDK 7e533a7, a.cloud 69ade351. Rooms, members, messages, reactions, read marks, search and files are in tables of our own; two writers and a reader are tested, and 50 people who write in 50 rooms while another room is held: nobody waits. Being measured on the server now: delivery and a room of 100,000 messages. Meetings are planned, changed and called off in the calendar app (`fe5f490`), run with two people.

**Next:** calls between two and in groups on our own tables, then the paths for Matrix programs. Then the score card again.

**Waits for:** `#[acloud::serve]` in a pair, the entry to the media server (CR 15), sending later (CR 7). Without a calendar app our page "Calendar" answers 403 until CR 30 is mended.

**Questions:** the branch `lead/calendar-storage` is not on the server of this repo. Is it to be read elsewhere? Until then I take my own way: one counter for each room, locked until the write is saved, so its numbers appear in the order of commits.
