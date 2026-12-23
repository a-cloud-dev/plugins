# Status of contacts

2026-12-23, 18:32 CET

- **Now:** on the new pair (server 9628b4f1, SDK d71ddcb), looked at in the browser. New: pictures in lists, mail and call from the list, copying, counts in the navigation. Two faults of commit c0f7fd4 are fixed: more than 9,999 contacts stopped the page, and the large picture covered the name.
- **For every plugin:** `count` of `NavItem` above 9,999 stops the whole page, and a large `Avatar` in a `Row` covers the text beside it (`CORE-REQUESTS.md`, 8).
- **Next:** a contact keeps its address after deleting and undoing; the merge suggestions faster than 144 ms.
- **Waits for:** row actions and `AppHeader` actions, since 2026-12-23, 11:20 CET.

## Questions

None.
