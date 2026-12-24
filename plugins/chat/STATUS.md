**leaves the core: step 3 stands, with our own tables behind it** (rooms, both kinds of sync, threads, files, read marks, encrypted rooms, keys, backup; matrix-nio and matrix-js-sdk walk through it against PostgreSQL). Step 2 stands for rooms, messages and calls. Step 4 comes after the release (CR 37).

# Status of chat
**Now:** 2026-12-24, on the pair SDK 9e4384e (0.91.0), a.cloud 52ea6e80; nothing of `acloud::chat` or `acloud::calls` is used. Rooms, members, messages, reactions, read marks, search and files are in tables of our own, with a counter for each room: two writers and a reader are tested, and 50 people who write in 50 rooms while another room is held. Nobody waits.
Measured on the release server: a room with 100,000 messages opens in 57 ms, a search 104 ms. **Others see a message after 157 ms instead of 360.** A channel with more than 1000 people took no messages (1000 pieces of work are the most for one call); mended, tried with 1503 people.
Calls between two and in groups: the app decides who may enter, signs the pass for the media server, silences, removes and ends. Picture and sound wait for CR 15.
**Phone:** an open conversation has one bar, the `AppHeader` of the kit 0.87.0 with way back, name, search of this conversation and menu; below it the face with presence, tabs and call buttons. Replies the same, the arrow leads back to the channel.

New from our own tables: an open channel is entered with one click, the list shows presence and the faces of a group. Score card and speed are measured again on this pair, pictures are new.
Walked as two people on phones through writing, files, search and calls: eight things mended (score card, sixth walk), among them the menu of a message by touch, the search inside a conversation, and a call that rang in the bell for ever.
**CR 30 walked:** without a calendar app "Calendar" says so and offers "Meet now"; installed later, it is found by itself. Planned on a phone, the guest sees it after 0.3 s. Arrows and month stand above the grid there now. CR 23 is gone too.
**Next:** the score card has 22 new lines from the public help; built: polls, chat with oneself, the pinned line on top, hidden channels, sorted files, the past for new members, a way back from a forwarded message. Mended: no notice of the cloud any more for a message one is just reading. New: channels where only who manages begins, archived teams, several messages forwarded at once. Then: tags for groups of people, colours for code.
**Waits for:** CR 15 (camera, microphone and an entered server in a surface); CR 38 (six small things on a phone and with a call, new: two cards for one call); from Calendar: `busy(people, from, to)`, so a meeting shows who is free (CR 29). After the release: CR 37, notices to phones, CR 35.

**Questions:** none. Your two answers are carried out: a deletion hides the message for everybody at once, undo brings it back whole, a job of the app clears it after 15 seconds; `FileBar` is gone.
