# Status of contacts

2026-12-24, 11:16 CET

**Leaves the core: step 3 stands.** Address books, cards, shares and the change counter are tables of this app (`src/shelf/`), CardDAV is plain code (`src/dav/`, `answer(request, account)`): PROPFIND, PROPPATCH, MKCOL, GET, HEAD, PUT, DELETE, COPY, MOVE, the three reports. On a.cloud 69ade351, SDK 7e533a7. Step 4 is written and held back, because this server refuses to install an app that claims `addressbooks/`.

**For Calendar, found in the shape I took over:** `xml/tree.rs` keeps `&amp;` in attributes and namespaces as it stands and writes it escaped twice. Mine is repaired.

- **Now, for Mail:** `find` and `known` stand: `acloud-plugin add --optional contacts`, how to use them is in `README.md`, "For other apps". Tried with a second app on a real server, also from a route that may only read: 13 to 33 ms with 10,000 contacts.
- **Now:** One bar and one search field: ours above the list is gone, the bar searches on every page, the tools of the list and of a selection stand in the head. This app opens no files, so there is no `FileBar`. The page of a person shows the next and last meetings, from the calendar app (`acloud-plugin add --optional calendar`, only in `src/meetings.rs`). Quick actions on one contact all arrive and keep their step in the history.
- **Next:** kit 0.85: title as heading of the content, actions in the one bar (all in `page/shared/Frame.tsx`).
- **Waits for:** since 24 Dec, 11:40: `addressbooks/` and `.well-known/carddav` free to claim, and `me().account` (CORE-REQUESTS 9). A run with a real screen reader is still open.

## Questions

1. Undo as a message at the edge (`Toast` with action), as Google shows it? It is said aloud and moves nothing, but stays up to 8 seconds when the page changes, with a dead button. If nobody replies: it stays in its line until a `Toast` goes with its page (request 8).
