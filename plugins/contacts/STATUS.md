# Status of contacts

2026-12-25, 08:15 CET

**Now:** version 0.3.2 on a.cloud 4e3818f9 and SDK 711f257 (0.92.0), pushed, all checks green. The round before the release is done, all six points; proofs in `SCORECARD.md`. New since then: a birthday belongs to the day at the place of the person, the app is called "Kontakte" in German everywhere, a note that was begun outlives a reload.

**Three patches for the platform, for your review:**
- `core-fix/agenda` (CR 10): the home page asks every app for the day of the person. Tried by Chat too.
- `core-fix/way-back` (CR 11): back on a phone leads out of an app again. Tried by Chat too.
- `core-fix/writing` (CR 12), on top of `unsaved` and `words`: an update of an app no longer takes the cursor away from whoever writes.

**Tried:** all `core-fix/*` but `installed`, together with Contacts in a real a.cloud. They apply without a conflict in this order: `bell`, `bell-update`, `search-ready`, `unsaved`, `keys/0003`, `agenda`, `way-back`, `panel-back`, `words`, `writing`. Findings are in the README of each branch.
**Next:** the pair with these patches: raise the birthday line, walk everything again. **Waits for:** that pair, the slot for mails and meetings (5), details in the directory (6). **Questions:** none.
