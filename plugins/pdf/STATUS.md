# Status

**Now:** ready for a review. On the new pair (server `9628b4f1`, SDK `d71ddcb`). New: export to Excel, own stamps kept, pictures in the listing, names for screen readers. All daily and weekly tools were driven in a real a.cloud.

**Next:** with the correction release: take out the slower saving (`surface/core/pace.ts`), save after 1.5 s again and try more than 40 saves in an hour. Then `download(name, blob)` for exports with the next pair. Known gaps: reading text in scans, checking certificates, mentions in comments, accessibility check of a file.

**Found in a.cloud, most urgent first** (`CORE-REQUESTS.md`)

- 0: uploads taken by `autosave` still count as waiting. After 40 saves or 256 MiB in an hour saving is refused with 413. This hits every editor that saves by itself. Confirmed, comes with the correction release; PDF saves less often until then.
- 1b: the picker for a folder is empty until one types, and "My files" is not in it.

**Questions**

None at the moment. Both answers of 18:00 are taken: exports go to Files until `download(name, blob)` comes.
