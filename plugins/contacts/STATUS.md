# Status of contacts

2026-12-24, 03:30 CET

- **Now:** on server f8849ccf, SDK b8509db. Email, Call, Message, Chat and Map are buttons under the name. The two faults of 02:45: blobs are read in 512 KiB at most; quick actions are calls and none is lost, but the history gave some of them to "another device", and refused some on one and the same contact; both are mended.
- **Next:** the search of the bar as soon as it is out; ours stands in one file for it, `page/parts/Search.tsx`, the head in `page/shared/Frame.tsx`. Own tables and the sync of phones are not touched here; reading and writing of cards stays in `src/shelf.rs`.
- **Waits for:** the one search field and the round button on a phone (next version, news of 02:30). A run with a real screen reader is still open.
- **Left as it is:** merge suggestions need 144 ms with 33,507 contacts. With 10,000 they need 99, which you accepted.

## Questions

1. Undo as a message at the edge (`Toast` with action), as Google shows it? It is said aloud and moves nothing, but stays up to 8 seconds when the page changes, with a dead button. If nobody replies: it stays in its line until a `Toast` goes with its page (request 8).
