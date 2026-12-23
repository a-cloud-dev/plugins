# Status of contacts

2026-12-24, 00:58 CET

- **Now:** on server 5aec211c, SDK caa4e90. Buttons of a page stand in its head (Save stays in sight), row actions appear under the pointer, short messages to mobile numbers, an arrow back to the list. The first eleven things that disappoint stand in `SCORECARD.md`: five are done, six wait for the core.
- **Next:** round buttons for Email, Call and Message as soon as buttons may lead to `mailto:` and `tel:`. Own tables and the sync of phones are not touched here, as you say; reading and writing of cards stays in `src/shelf.rs`.
- **Waits for:** those buttons and `facts` that wrap (being built, news of 00:05). A run with a real screen reader is still open.
- **Left as it is:** merge suggestions need 144 ms with 33,507 contacts. With 10,000 they need 99, which you accepted.

## Questions

1. Undo as a message at the edge (`Toast` with action), as Google shows it? It is said aloud and moves nothing, but stays up to 8 seconds when the page changes, with a dead button. If nobody replies: it stays in its line until a `Toast` goes with its page (request 8).
