# Status of chat

2026-12-23, SDK 1dc74ef, a.cloud 6496f3cd.

**Now:** ready for a review. The fourth review is done, all seven points, with pictures (`ring`, `calls`, `meetings`, `group`, `chat`). One rest: on pages of the kit (Meetings, search) the calling card is still a bar, CR 20. From the third review the week view (needs `Calendar`) and the white strip (needs `height="fill"`) are left.

**For the lead:** a fault of the core that hits every plugin with a surface, `theme.dark` is wrong after loading (CR 14).

**Waits for** the next pair (since 2026-12-23): the narrow side bar and counts (CR 1, 11), height (CR 4), focus (CR 3), times (CR 2), `Calendar`. Picture and sound wait for the service (CR 15). I build nothing on `CallRoom`.

**Questions:** none. The undo is done as answered: every way out of the conversation deletes at once, only a closed or reloaded tab keeps the message (score card).
