# Status

**Now:** the four points of the review of 19:15 are mended, please walk them again: words are kept however a field goes away, a paragraph flows on in one box, organising comes back to the page one was at, a phone shows one sheet at a time. Found on the way: on a phone the lower bar lay below the screen; leaving did not wait for a save under way. Left as it is: a justified paragraph with mixed fonts becomes ragged when changed (the engine cannot do it), and a ragged one can get a little narrower when the file is opened anew.

**Next:** with the correction release: take out the slower saving (`surface/core/pace.ts`), save after 1.5 s again and try more than 40 saves in an hour. Then `download(name, blob)` for exports with the next pair. Known gaps: reading text in scans, checking certificates, mentions in comments, accessibility check of a file.

**Found in a.cloud, most urgent first** (`CORE-REQUESTS.md`)

- 0: uploads taken by `autosave` still count as waiting. After 40 saves or 256 MiB in an hour saving is refused with 413. This hits every editor that saves by itself. Confirmed, comes with the correction release; PDF saves less often until then.
- 1b: the picker for a folder is empty until one types, and "My files" is not in it.

**Questions**

None. When a folder is refused, PDF now says so and opens the picker again; tried only up to the picker, because no folder can be chosen in it yet (1b).
