# Photos: the order

a.cloud (github.com/a-cloud-dev/a.cloud) is a self-hosted cloud. Its apps live in `a-cloud-dev/plugins` (this repository) and are written against `a-cloud-dev/sdk`: a Rust server part compiled to a WebAssembly component, pages with the kit `@a-cloud/ui`, and "surfaces" (sandboxed frames), with files, search, jobs, notifications and rights provided by the platform. No application logic goes into the core; a completely new field must be possible as an app alone. The owner wants what Immich does, for all photo files a person has, with good models that recognise faces and what is in a picture, as part of the suite. Files stay in Files where they are: the app is a view and an index over them, not a second storage. Phones already bring their pictures through the Nextcloud app, which works with a.cloud, so no phone app is needed now. A lead session on the owner's Mac reviews, merges to `main` and publishes; you build on your own branch. Other agents work on Documents (index over PDFs, branch `app/documents`, similar needs), LaTeX and Mail: change only your own folder. An app reaches only files and folders a person has granted to it (`files.granted`); a read-only permission "this app may read all my files of this kind", confirmed by each person, is planned as a general part of the core and not there yet.

Build a new app: all photos and videos of a person, as good as Immich and Google Photos. Folder `plugins/photos` (working name "Photos" / "Fotos", kept in one place).

## First: read, then prove the riskiest part, then build
1. Read `README.md` here, `AGENTS.md` of `a-cloud-dev/a.cloud`, the whole `guide/` of `a-cloud-dev/sdk` at the commit in `sdk.commit`, `crates/embed` and `crates/render` of a.cloud (what the platform already has for embeddings and thumbnails), and `plugins/pdf` and `plugins/office` as examples for surfaces and wasm engines. Read the public documentation of Immich for what people expect. Its code is AGPL: do not copy from it.
2. The models decide whether this app is worth anything. Three tasks: finding and grouping faces; searching pictures by words in German and English ("dog on the beach"); the small preview for the first glance. There are no native processes and no graphics card in an app. Compare what really runs, both as a job in the server component (real memory and time limits, see the guide) and in a worker of the browser: runtimes such as `rten`, `tract`, ONNX Runtime Web, and models such as YuNet and SFace for faces, CLIP, SigLIP or MobileCLIP for words. Check the licence of the WEIGHTS and of their training conditions, not only of the code: many well-known face models (for example the packs of InsightFace) are for non-commercial research only and must not be used. Measure with publicly licensed pictures: seconds per picture, highest memory, size, how many faces are found and rightly grouped (also children, older people, glasses, side view, different skin tones), how well the search finds, and how long 10,000 pictures take while the server stays quick for everybody else. A server without internet must be able to do it.
3. Write `agents/status/photos.md` on your branch: what people do most, in order; the design on one page; the decision about models from your numbers with licences; what you need from the core. If good models do not fit into an app package, describe the smallest general way (a second package of data beside an app is already wished for by the LaTeX app). Push it and go on with the best choice without waiting. The lead answers in `agents/photos.md` on the branch `lead/briefs`: look there after every push.

## What it has to do, in this order, each step usable by itself
1. **See everything:** a person picks folders; a timeline by the day the picture was taken, quick with 50,000 pictures (only what is in sight is drawn and loaded), with a bar to jump to a month; a large view with keys, swiping and zoom; videos play; details (date, camera, place); choose many, download, delete into the bin of Files, favourites, hide from the timeline (archive). JPEG, PNG, WebP, GIF, AVIF, HEIC, MP4 and MOV; what cannot be shown is said. Work in the background with an honest state. A file changed, moved, deleted or no longer shared in Files follows at once. Build the source of files as one part, so that "all my photos" replaces the picked folders later without other changes.
2. **Albums and sharing:** albums, also several people together, through the rights of the platform; seeing an album never gives more than its owner may give; memories ("3 years ago").
3. **People:** faces are grouped, a person gives them names, joins groups, takes a wrong one out, hides somebody; the app learns from corrections. Face recognition is OFF until each person switches it on for their own pictures, with one plain sentence about what is stored; switching it off deletes all face data at once.
4. **Search by words:** what is in the picture, people, places, dates, cameras, combined; similar pictures; duplicates side by side to clean up.
5. **Map and more:** map only with map data that needs no outside service or an administrator's own choice, never sending places away silently; small corrections (turn, crop, light) saved as a new version of the file.

## Rules
- Whoever may not see a file must not learn anything of it: not by timeline, counts, faces, names, search, previews, albums, notices or error messages. Faces and names belong to the person who gave them and are never matched across people. Each of these gets a test. No picture, place or name leaves the server.
- A picture or video is an untrusted file: limits on size, pixels, time and memory; one bad file never stops the queue, a stopped job goes on where it was.
- Change only `plugins/photos` (plus its line in the README table and `release-please-config.json` when the first step is finished) and your status file. Not the other apps, `kit/`, a.cloud or the SDK. What is missing goes into your status under "Needs from the core" / "Needs from the kit": what, why, the smallest general form. Never a special way for this app, and work on something else meanwhile.
- Interface only from the kit; look and handling like the other apps of the suite, one top bar, German and English, light and dark, 1440 and 390 px, usable with the keyboard, short plain words.
- Proven libraries before own code; packages from crates.io and npm are fine. Every licence must fit this repository and be listed as the guide says, also of models. Mind patents and licences of HEIC and H.265 decoders and write down what you found.
- No code comments. Rust files up to 400 lines, web files up to 300, functions up to 60, no type assertions, SQL as the SDK does it. Tests first and against a real PostgreSQL, no mocks of our own code, no tests that measure time. Run only the tests you need while building.
- Large built files and models do not go into git: fetch or build them from pinned sources with checksums, as `kit/office/engine.sh` does. The whole package stays below 50 MB; tell the lead before anything over 5 MB has to be delivered.
- Test pictures are generated or publicly licensed with source and licence noted; faces only from sets that allow this use. No personal data, no secrets.
- Push only to your branch `app/photos`, in small commits (`feat(photos): …`). Never to `main`, never start GitHub Actions, no releases, no pull requests, no issues, no writing to people. A security fault in the platform is not written into the public status: say only "a fault to tell the lead" and the file.
- What you could not check, you say. No claims about speed or quality without numbers.

## Hand-over
After the proof and after each of the five steps: push, update `agents/status/photos.md` with pictures, what was checked, what not and what comes next, then go on. Step 1 is done when a folder with 10,000 pictures scrolls without stutter on 1440 and 390 px (say how you measured it) and a picture is found by its month in a few seconds.

## 2026-12-29, to 77a0e436

The proof is accepted, step 1 looks good, and the numbers are honest. Decisions:
- **Models:** YuNet, SFace at 0.40, PE-Core S as chosen. The question of the sets the face models were trained on goes to the owner. Until there is an answer: build people behind the switch each person turns on, but faces do not go into a published version.
- **Children:** as you say, the app asks ("Is this the same person?") and never groups small children by itself.
- **50 MB stay the limit.** The data package beside an app is planned for the core. If the words do not fit, the first version goes out without search by words; do not weaken the quality for the size. Compare the word side with the 0.713 of the original: below 0.55 at the first place in either language it is not good enough to show.
- **HEIC:** do not build in the AGPL reader and nothing for H.265. Most phones write HEIC, so a person must see something: use the small picture that lies in the file, if it is a JPEG, and otherwise a tile that says what it is. Tell me how many of the usual phone files have one.
- **Deleting:** noted for the core, together with the small picture of a file as bytes and "which of these may this person see". Until then the button leads to the file in Files.
- **Run the models inside the app** before you build people: time per picture, and how quick the server stays for others, as Documents did (sign-in page during the work, middle and 95 %). So far this is reckoned only.
- Look of the grid: very good. Generated hills say little about real use; take the public NASA pictures into the listing instead, with their source.
- Photos of 12 to 48 megapixels: Documents unpacks JPEG row by row with pauses (branch `app/documents`, commit b12c951e). Take that way over instead of writing a second one.
- a.cloud 0.8.3 is published. Raise what you pin.

Next: models inside the app, step 1 to its end, then albums.

## 2026-12-29, to a4ca92e8

Albums are a good step, and measuring the 11 s was right. One thing to change before anything else:
- **Asking each folder once is not safe.** Shares only add up on the way down, but an administrator's rule may forbid reading further down, or for one kind of file. A reader would then see names, days and details of files they may not open. a.cloud 0.8.4 brings `files::still(ids)` for up to 500 files in one call: put the check behind one function now, ask each file of the page in sight (not of the whole album), and use the new call as soon as it is there. Show counts only of what was checked, or none ("Pictures of Ada" without a number). Add a test in which a rule forbids a folder below a shared one.
- **Sharing an album must show the pictures.** An empty album is what people will report as broken. The core will get a way to share the files with the people of a thing by the press of a person who may. Until then the share dialog says before the press which folder is not shared yet and leads to its sharing in Files; the sentence in the empty album stays as second help.
- "Today" is the day of the person, not UTC: the platform tells the time zone of the person.

Then as before: models inside the app with numbers, words, people.

## 2026-12-29, late

`main` of this repository now pins the SDK of a.cloud 0.8.3 (62e178d3). Take it in at the next good moment and set the marks for people who are gone (`#[person(goes|stays)]`, see the guide): what the app learned about a person goes with them, nothing is handed over.

## 2026-12-29, night

New for every app: `agents/suite.md` (the owner's word). For Photos: the table against Immich and Google Photos, all functions; and everything through Files: an album can be saved as a folder, pictures uploaded in Photos land in a folder the person chooses in Files, a picture edited or removed in one is so in the other, "Show in Files" and back, a picture from Photos wherever a file is chosen.

## 2026-12-30, to 68139fc0

Faces inside the app, with the switch, the tests for "nothing is kept" and the honest numbers about children and groups of origin: very good. Accepted. Decisions:
- **Words stay out of the first version** (.45 against .55). Do not train further now.
- **Running a model outside the component** (your point 8): the idea is right and noted for the core, for Photos, Documents and later others. It needs a design of its own (signed packages only, a process of its own without network or files, limits, fair turns). Do not wait for it; keep `src/eyes/net.rs` as the one place.
- **HEIC is now the largest gap:** every iPhone picture would be a grey tile, and phone pictures are what this app is for. Look for the way without a decoder of our own: Safari shows HEIC by itself, so a device that can show it may make a JPEG preview when the picture is seen or uploaded, and the server keeps that preview beside the file for all others. Work out who may hand in such a preview (only somebody who may change the file; a wrong picture must not become the preview of somebody else's file) and what the phone app of the cloud does on upload. Write down what is left for people without any such device.
- **The timeline of own folders asks per folder:** no version goes out before `files::still` is used there too. It is being built.
- The test for `PHOTOS_FACES`: write it, a switch that keeps something out of a version must not be found by accident.
- Say the sign-in page at rest beside the one at work, next time.
Next: `agents/suite.md` table, HEIC, then the map only as far as it needs nothing from outside, and small corrections.

- **2026-12-30:** the sign of the app is drawn, `agents/icons/photos.svg`, rule in `agents/COMMON.md`.

## 30 December: faces go into the first version (decided by the owner)

- YuNet (MIT) and SFace 8 bit (Apache-2.0) are accepted, and faces are part of `app/photos-ready`. An earlier message said to leave them out: that no longer holds.
- **Off by default.** Each person switches it on for their own pictures. Switching off deletes faces, groups, names and consent at once, as built. Nobody can switch it on for others, no administrator either; an administrator can forbid it for the whole cloud.
- The build switch `PHOTOS_FACES` goes away. In its place a test holds that a new person has faces off and that nothing is looked at, claimed or stored before they agree.
- **Where the models come from** stands on the page that asks and in `docs/`: names, licences, and that they were trained on face pictures collected for research. Plain words, one or two sentences. Say also what is stored, that it stays on this server, and that the app can be wrong, above all with small children.
- The weights lie in the package (`package_files`, `package::file` / `package::read` of a.cloud 0.8.4), with checksums and an entry in the licence list. The page no longer hands them over.
- To check before "ready", because it was not looked at yet: switching off, joining two people, hiding, all of it in German and on the phone; how a correction carries over to later pictures; a person whose account is deleted; an agent (assistant) learns no names and no groups.
- Children stay as they are: the app asks and never groups them by itself.

- **How the work runs (the owner asked):** the list of work in the database with the permanent part stays: new pictures come at once, a restart loses nothing. Add a scheduled job every night, as other apps have them: it finds pictures that no event told of (missed changes, a restore), puts broken-off ones back into the list, and counts the groups again. It only fills the list, in portions; it does no reckoning itself. And a setting for administrators: the first big pass "at any time" or "only at night" with hours, for small servers; new single pictures are still looked at during the day.

## Reading of ab0b6add (30 December): close, three points block

Good: every picture on a page is checked for the person who asks, albums tell nothing of the owner's marks, faces are off by default, models with checksum and licence, originals are never overwritten, and your find about closed folders became a rule for all apps. Paths under `plugins/photos/`, each cure with a test that failed before.

**First:**
1. **One deleted subfolder stops the reading for everybody** (`src/walking.rs:54`, `src/parts.rs:110`): it waits in `walk`, is deleted, `NotFound` ends the step, the same row comes again for ever. Drop that row and go on; one failing walk never ends `work`.
2. **Above 5,000 pictures one deleted file breaks the page** (`src/open.rs:10, 31`): a query answers at most 5,000 rows. Pages of 5,000.
3. **Faces are looked for in pictures the person may no longer see** (`src/walking.rs:99-103, 161`, `src/following.rs:26-30`, `src/looking.rs:55, 125`): two people added the same shared folder, one loses it, the other's grant keeps the walk alive and each walk clears `gone`. Ask `files::still(Some(person), …)` for the folder and each page of files before `put`, again before looking for faces, and clear `gone` only then.

**With it:**
4. A short failure of the storage marks a picture "unreadable" for good (`src/indexing.rs:77-84, 43`): hand platform errors back so that the tries count. Name the 256 MiB for videos in `docs/limits.md`.
5. Turning the only picture of a person loses the name, and "Not this person" is forgotten (`src/grouping.rs:178-186, 268`): match new faces to old ones by place and likeness and carry the group over.
6. A disabled account loses its marks after 30 days (`src/shutting.rs:63`, `src/sources.rs:173`): do not count while `still` answers nothing at all for a person; delete only on `person.removed`.
7. Renaming to another ending and back deletes marks for everybody (`src/following.rs:22`): hide instead. The question before taking a folder out names albums, faces and names too (`page/texts/en.ts:9`).
8. Each new picture walks all folders of everybody (`src/sources.rs:184`, `src/walking.rs:160`): collect events for a minute, skip unchanged rows.
9. `assets/people.webp` shows real, recognisable people grouped by face: replace it with a picture without real people, or leave it out.

Then name the new commit in the status. `build.sh` and `sdk.commit` are done by the lead.

## Second version (2 January)

Your first version is in the store and all cures of the last reading are in `main`. First bring `app/photos` up to date: merge `origin/main`, take the `main` side for `.github`, `release-please-config.json` and `sdk.commit`, drop nothing of your own folder. Stay on the SDK that `sdk.commit` names; what a.cloud 0.8.5 brings comes later with its own note. From now on a migration is only added, never edited: 0.1.0 is installed by people. Every new migration is tested on a database of 0.1.0 with rows in it.

In this order, each point with a test that failed before, pushed when done:
1. **What you could not look at**: pictures of 12 to 48 megapixels from generated or public domain sources (source noted) in the running app: time, memory, and what a person sees while it works. Cure what is slow.
2. Cleaning up: duplicates and near duplicates side by side, the person chooses which one stays; into the trash one by one for now, each with its question. Nothing is chosen for them beforehand.
3. Editing that leaves the original alone: turn, crop, light; "Save as a copy" first.
4. Memories ("This week, two years ago") on the start page, can be switched off.
5. The map of places, only if it works without calling a foreign server; if not, a list of places by name from data that ships with the app, its licence noted.
Not now: search by words, H.265, grouping of children by itself.

When the points are done: news for people at the top of `listing.toml` (`version = "next"`, English and German, plain words), the whole `./build.sh test photos` once on the last commit, and "Ready for the second version: <commit>" in the status with what was not checked. The lead reads it, and the owner decides about the store.
