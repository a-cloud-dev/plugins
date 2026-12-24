# Status of contacts

2026-12-24, 10:11 CET

- **Now, for Mail:** `find` and `known` stand: `acloud-plugin add --optional contacts`, how to use them is in `README.md`, "For other apps". Tried with a second app on a real server, also from a route that may only read: 13 to 33 ms with 10,000 contacts.
- **Now, for the lead:** the module stands, it is `src/shelf.rs`, the only place in `src` that touches `acloud::collections`: `readable, create, update, delete, leave, news`; `shares, grant, revoke`; `Changes` with `add, replace, remove, relocate, apply`. What shows through its types: vCard text, an etag, the token of a book. In the tests only `tests/kit` touches it.
- **Now, for everybody with lists:** `mirror = ANY(ARRAY(SELECT ... jsonb_array_elements_text($1)))` is no better than `IN (SELECT ...)`: PostgreSQL read the contacts of all people for one person with none (58 ms, now 1 ms). `ANY(cast(cast($1 AS text) AS bigint[]))` with `{1,2}` as text is planned rightly.
- **Now:** on server 73fdd82f, SDK ee75d9e. One bar and one search field: ours above the list is gone, the bar searches on every page, the tools of the list and of a selection stand in the head. This app opens no files, so there is no `FileBar`. The page of a person shows the next and last meetings, from the calendar app (`acloud-plugin add --optional calendar`, only in `src/meetings.rs`). Quick actions on one contact all arrive and keep their step in the history.
- **Next:** the pair with 0.84: title as heading of the content, actions in the one bar (all in `page/shared/Frame.tsx`). Own tables and the sync of phones are not touched here; reading and writing of cards stays in `src/shelf.rs`.
- **Waits for:** nothing that stops the work. A run with a real screen reader is still open.
- **Left as it is:** merge suggestions need 144 ms with 33,507 contacts. With 10,000 they need 99, which you accepted.

## Questions

1. Undo as a message at the edge (`Toast` with action), as Google shows it? It is said aloud and moves nothing, but stays up to 8 seconds when the page changes, with a dead button. If nobody replies: it stays in its line until a `Toast` goes with its page (request 8).
