# Status of chat

2026-12-24, **on the second pair of 24 December**: SDK b8509db (kit 0.77.0), a.cloud f8849ccf. Taken without a change. The speed below was measured on earlier pairs.

**Now:** what the pair brought is taken up: a call rings with the card of the kit on every page; a running call stays as a small window in the chat and in other apps; the head of the calendar is the kit's own and fits on phone and tablet; found words are set off; people look as on other pages; the areas stand on a tablet. Our list stays in the surface (reason in CORE-REQUESTS). Walked as somebody who comes from Teams (ten things, score card at the end): search now offers people and chats and has filters in words, a new message is one form, a chat of two no longer offers to leave. The list of chats stays beside search, saved and new messages. Links kept in a chat open with one press. Axe run again: what is left is the core's (CR 14). Second walk through a channel: files are shared from their own tab, clearer words. Third walk, on the phone: **the newest chat did not open there**, mended. **Next:** what you find. For the one search field: what ours needs stands in `page/shared/query.ts` and `page/screens/Search.tsx`, and it works from the address alone.

**The two faults of 02:45:** we read no blob in pieces. Changes go through `useCall` and are not lost, but of two chats pressed within about 100 ms the first stays open (CR 25: for a `get` the last press should win, not wait in a line). Nothing built around it. **Two more faults of the core found on the way:** in the calendar the card is covered by the head of the days, "Accept" cannot be pressed (CR 23, one line in `noticeHost.ts` or `isolate` on the page); a file of 60 MB is uploaded and then refused by the message, whose limit is still 20 MB (CR 24).

**Speed** is measured on the pair d71ddcb / 9628b4f1 (score card, 4): a chat with 10,000 messages opens in 69 to 82 ms, a message is with the other person after 337 ms. Pages answer a little later than before the pair. Also measured: 465 chats of one person, and 30 pages at once. That showed a fault, now mended: the list left out what lay behind the newest 80 of a group without a word, and finding did not find it. All windows with a form gone through on a.cloud a2f98fe7, by click and by Enter: team, channel, section, status, reminder, forward, meeting, join, link in a chat. All answer.

**Strict pass** on this state: a stranger is refused at every address of a private chat and team (32 calls, 7 pages), a plain member cannot remove, rename or promote; axe finds only faults of the core.

**Waits for** the service for picture and sound (CR 15), sending later (CR 7). I build nothing on `CallRoom`.

**Questions:** none.
