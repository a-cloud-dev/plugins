**leaves the core: step 3 stands, with our own tables behind it** (rooms, both kinds of sync, threads, files, read marks, encrypted rooms, keys, backup; matrix-nio and matrix-js-sdk walk through it against PostgreSQL). Step 2 stands for rooms, messages and calls. Step 4 comes after the release (CR 37).

# Status of chat
**Now:** 2026-12-24, on the pair SDK 871c1bf, a.cloud 873c51e5; nothing of `acloud::chat` or `acloud::calls` is used. Rooms, members, messages, reactions, read marks, search and files are in tables of our own, with a counter for each room: two writers and a reader are tested, and 50 people who write in 50 rooms while another room is held. Nobody waits.
Measured on the release server: a room with 100,000 messages opens in 57 ms, sending takes 60 ms, a search 104 ms; with 465 chats a page takes 80 ms. Others see a message after 360 ms; 200 of them are the fixed gathering of the server, **CR 32**.
Calls between two and in groups: the app decides who may enter, signs the pass for the media server, silences, removes and ends. Picture and sound wait for CR 15.
**Phone:** an open conversation has one bar: way back, name, presence, search and menu stand in the bar of a.cloud, below it only the tabs with the call buttons; the bottom bar gives its room to the messages. Replies the same, the arrow leads back to the channel. It is a `FileBar`, because `AppHeader` still draws a bar of its own.

New from our own tables: an open channel is entered with one click, the list shows presence and the faces of a group. Score card and speed are measured again on this pair, pictures are new.
Walked as two people on phones through writing, files, search and calls: eight things mended (score card, sixth walk), among them the menu of a message by touch, the search inside a conversation, and a call that rang in the bell for ever.
Teams, channels, members and settings walked too; meetings cannot be, before CR 30.
**Next:** answers to a review; the next pair when it is named for chat; CR 15 as soon as it is there.
**Waits for:** CR 32 (delivery under 100 ms), CR 15 (camera, microphone and an entered server in a surface), CR 30 (without a calendar app our page "Calendar" answers 403), CR 38 (menus of the bar on a phone). After the release: CR 37, notices to phones, CR 35.

**Questions:** May a conversation use `FileBar` on a phone? If nobody answers: yes, until the bar takes actions of a page without a file. May the server carry out a deletion five seconds after a person asked for it, so that a closed tab does not keep the message? It would be a job that acts for a person. If nobody answers: no, it stays as it is.
