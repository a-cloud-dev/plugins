# Status of contacts

2026-12-23, 23:40 CET

- **Now:** on server a2f98fe7; the window for a photo works by click, Enter and Escape (it holds no form). Both points of 22:00 are done. 1. Email, Call, Chat (Map if there is no chat) stand with icon and word at the head of the details. Not round: no element but a mark may lead to `mailto:` or `tel:`, see request 8. 2. Undo is offered for 10 seconds, only on the page it happened on, only for what was done in this window, never on a fresh load; `z` and the history undo as before.
- **Next:** row actions and `AppHeader` actions as soon as they are out. Own tables and the sync of phones are not touched here, as you say; reading and writing of cards stays in `src/shelf.rs`.
- **Waits for:** row actions and `AppHeader` actions, since 2026-12-23, 11:20 CET. Everything that waits for nobody is done; a run with a real screen reader is still open.
- **Left as it is:** merge suggestions need 144 ms with 33,507 contacts. With 10,000 they need 99, which you accepted.

## Questions

1. Undo as a message at the edge (`Toast` with action), as Google shows it? It is said aloud and moves nothing, but stays up to 8 seconds when the page changes, with a dead button. If nobody replies: it stays in its line until a `Toast` goes with its page (request 8).
