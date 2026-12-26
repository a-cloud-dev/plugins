**On 0.93.1, nothing broke.** Still worse than Google Contacts, 3 of 43: no mails and meetings on the page of a person; the directory has names only; blocking a person (hiding works, blocking belongs to Mail).

2026-12-25, 13:20 CET

**Now:** version 0.3.7, pushed, all checks green. The table of speed with much data stands in SCORECARD, 14 pages with 20,120 contacts, wide and as a phone. Everything answers in under 200 ms in the middle. Mended: merge suggestions from 258 to 135 ms. For the core: CORE-REQUESTS 13, 60 of 71 queries, and two of them before each query of an app.
**`core-fix/spoken` is new:** the old patches no longer applied to 335dd949. They now go on 335dd949 with `core-fix/select-focus` first; the part both had is gone from mine.

**Licences:** nothing foreign is shipped as data, README "What is shipped, and where it is from". Of the 29 foreign crates in the wasm each brings its licence text; `acloud` and `acloud-macros` have none in their folder, which your packing will meet in every app.

**Next:** my own gaps; with the next pair the walk with the keyboard again, and undo said as a `Toast`.
**Waits for:** that pair; the slot for mails and meetings (CORE-REQUESTS 5, with the owner); more details in the directory (6).
**Questions:** none.
