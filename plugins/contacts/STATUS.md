# Status of contacts

2026-12-24, 08:53 CET

- **Now:** on server 73fdd82f, SDK ee75d9e. One bar and one search field: ours above the list is gone, the bar searches on every page, the tools of the list and of a selection stand in the head. This app opens no files, so there is no `FileBar`. Quick actions on one contact all arrive and keep their step in the history.
- **Next:** the pair with 0.84: title as heading of the content, actions in the one bar (all in `page/shared/Frame.tsx`). Then the next meetings with a person, through the function `between` of the calendar app. Own tables and the sync of phones are not touched here; reading and writing of cards stays in `src/shelf.rs`.
- **Waits for:** nothing that stops the work. The word of Calendar that `between` stands, since 24 December, 09:09 CET. We find a person among the `guests` by the mail address, so these need one each. A run with a real screen reader is still open.
- **Left as it is:** merge suggestions need 144 ms with 33,507 contacts. With 10,000 they need 99, which you accepted.

## Questions

1. Undo as a message at the edge (`Toast` with action), as Google shows it? It is said aloud and moves nothing, but stays up to 8 seconds when the page changes, with a dead button. If nobody replies: it stays in its line until a `Toast` goes with its page (request 8).
