# Photos: status

Branch `app/photos`. Written 29 December 2026 after the proof, most of step 1, step 2 and the first run of the face models inside the app.

| Step | State |
| --- | --- |
| Proof of the models | decided for faces and the picture side of search; the word side is trained and **not good enough to show** |
| 1 See everything | usable; deleting is missing because the platform has no way for it (see Needs) |
| 2 Albums and sharing | usable; a shared picture needs its file shared in Files too (see Needs) |
| 3 People | usable on the test server behind the switch, with tests for its privacy rules; the open points are listed below |
| 4 Search, 5 Map | not started |

![Timeline at 1440 px](../../plugins/photos/assets/timeline.webp)
![Large view](../../plugins/photos/assets/large.webp)
![Phone, dark, German](../../plugins/photos/assets/phone.webp)

## What people do most, in order
My reading of the public documentation of Immich and Google Photos, not a survey.
1. Look at the newest pictures. 2. Go to a time ("summer 2022"). 3. Open one, swipe on, zoom. 4. Find a person. 5. Find by a word. 6. Send or download a few. 7. Share an album. 8. Clean up: delete, archive, duplicates. 9. Look back at the same day years ago. 10. See where it was.

## Design
- **Files stay in Files.** One row per person and file: date, size, camera, place, a blurred first glance of about 25 bytes. Two people with the same file have two rows, so marks, and later faces and names, never touch each other.
- **The source of files is one part** (`src/sources.rs`, `src/walking.rs`). Picked folders today; "all my photos" replaces them there.
- **Rights are asked at each request.** A folder a person can no longer open is left out of days, counts, cells and details at once; the rows are cleaned up afterwards.
- **The grid knows only counts per day.** Cells are equal squares, so the whole height is exact without loading anything. The page sends the 360 pictures around what is in sight.
- **Background work** goes in small steps, 20 files at a time, starts again where it stopped, and gives up on a file after three tries. The header says how many wait and how many cannot be read.

## The models

### Decision
| Task | Model | Licence of the weights | Size |
| --- | --- | --- | --- |
| Find faces | YuNet | MIT | 0.2 MB |
| Tell faces apart | SFace, 8 bit | Apache-2.0 | 9.8 MB |
| What is in a picture | PE-Core S 224, 8 bit, in two parts | Apache-2.0 | 27.9 MB |
| Words, German and English | own small text model taught by PE-Core | not shown | about 13 MB |
| First glance | ThumbHash, no model | MIT | 25 bytes per picture |

About 51 MB with the text model at 13 MB, and the limit is 50 MB for the whole package. **It does not fit yet**; the text model has to become smaller, or the models go into a package of data (see Needs). **For the lead: this is more than 5 MB to deliver.** Nothing of it is in git.

Runtime: `rten`, in the component. Everything runs on the server; the browser is not needed, so pictures are worked through while nobody is there.

### Licences, honestly
- Out, research or non-commercial only: the InsightFace packs, MobileCLIP and MobileCLIP 2, MetaCLIP 2 with mT5 (CC BY-NC).
- SigLIP 2 is Apache-2.0 but about 1.5 GB.
- YuNet was trained on WIDER FACE, SFace on public research face sets. The weights are released under MIT and Apache-2.0; the sets themselves were collected for research. **That is a decision for the owner, not for me.** I found no usable face model without this question.
- HEIC and H.265: the only pure Rust decoder I found, `heic` 0.2.1, is AGPL-3.0-only or commercial. The AGPL fits this repository. Its own text points to patent concerns for H.265. I have not built it in. HEIC is read for date, size and place, and shown only by browsers that can.

### Faces
Finding, FairFace (CC BY 4.0, 624 portraits, 64 to 70 per age group, 84 to 90 per group of origin): one face in the middle found in 624 of 624. These are cut close to the face and say nothing about small or hidden faces.

Grouping, NASA pictures of 24 astronauts (384 pictures, 598 faces, among them glasses, helmets, side views, older people, different skin tones):

| | in the right main group | group is pure | groups per person |
| --- | --- | --- | --- |
| SFace 8 bit, 0.35 | 97.6 % | 89.6 % | 1.2 |
| **SFace 8 bit, 0.40** | 94.1 % | 96.1 % | 1.5 |
| SFace 8 bit, 0.45 | 90.8 % | 97.5 % | 1.8 |
| AuraFace (260 MB), 0.35 | 100 % | 100 % | 1.0 |

Read this with care: **the names were given by grouping with AuraFace at 0.35**, so AuraFace is right by definition there and SFace is measured against it, not against a person who checked. I looked through the first 16 faces of each of the 24 rows and saw no wrong one, but did not check what AuraFace left out.

Weak: **small children.** Two different children of 0 to 2 years are taken for the same person in 20 % of pairs at 0.45, at 3 to 9 years in 1.8 %, for adults between 0 and 0.3 %. People will have to correct there, and the app should ask instead of grouping by itself. The same child over the years is not measured.

### Search
600 pictures, 1,200 English captions (Crossmodal-3600), the right picture among the first 1 / 5 / 10:

| | 1 | 5 | 10 |
| --- | --- | --- | --- |
| PE-Core T 256 | .428 | .636 | .688 |
| PE-Core S 224 | .713 | .918 | .957 |
| **PE-Core S 224, 8 bit** | .697 | .914 | .962 |

These use the original English text model. It is large and knows no German. The own text model, finished: .452 / .757 / .849 in English, .451 / .735 / .824 in German. Both are below the .55 you set for first place, so **the first version goes without search by words**. Size and quality in 8 bit were not measured.

### Time and memory
wasmtime 48, one thread, this machine with other work beside it:

| | ms | fuel | largest piece | memory |
| --- | --- | --- | --- | --- |
| YuNet, 640 px | 224 | 2.1e9 | 0.52e9 | 43 MiB |
| SFace, per face | 189 | 1.9e9 | 0.29e9 | 24 MiB |
| PE-Core S, both parts | 870 | 11.1e9 | 0.54e9 | 30 MiB |

A step may use 1e9 fuel and 64 MiB, so every model is cut into pieces that fit. **Reckoned, not run:** about 1.3 s of computing per picture with one face; at the allowed half core about 2.6 s, so 7 hours for 10,000 pictures. This was the forecast of the proof; the real run is below.

In Chromium, one thread: YuNet 126 to 203 ms, SFace 113 to 443 ms, first part of PE-Core 181 to 384 ms, depending on runtime and format. No big gain, so no second way. ONNX Runtime Web is 14.8 MB of wasm, `rten` about 3 MB. `tract` 0.23 is out: built the same way it is 21.5 MB of wasm, and a component may have 8 MiB. I did not measure its speed.

JPEG over about 20 megapixels does not decode within one step.

## Faces inside the app: the real run
a.cloud 0.8.3 on 4 cores, the 384 NASA pictures (about 1280 px), 75 s in the middle of the work:

| | |
| --- | --- |
| Pictures done | 36, with 53 faces: **2.1 s per picture**, so about 6 hours for 10,000 of this size (reckoned) |
| Sign-in page meanwhile, 1,351 calls | middle 4.8 ms, 95 % within 8.0 ms, longest 43.5 ms. I did not measure the same page at rest, so I cannot say how much the work adds |
| Processor and memory of the server at the end | 118 % of one core, 87 MiB |

- **A mistake the real run found:** finding faces took 1.5 to 1.6e9 fuel in one piece, over the limit of 1e9, so the running part ended at every picture. It is now six pieces of at most 0.46e9, with the same result to the bit. The server wrote nothing about it into its log; I found it with wasmtime and the same limits.
- Large photos, in my test program and not in the app: 12 megapixels unfold in 25 pieces with 1.9e9 fuel, 48 megapixels in 49 pieces with 7.0e9, at most 34 MiB.
- **The same models outside the component,** ONNX Runtime 1.32, one thread, against `rten` in wasmtime: finding 9 ms against 151 ms (the 151 include about 10 ms of preparing the picture); telling one face apart 39 ms with the full weights and 112 ms with the 8 bit ones, against 147 ms.
- **Grouping in the app's own code,** the same NASA faces in four random orders: 92 to 96 % of a person in the main group, groups 93 to 95 % pure, 1.4 to 1.5 groups per person. The names still come from AuraFace, not from a person who checked.
- **Small children are not grouped by the app itself.** A small sum over the face numbers says "child", learnt from one half of FairFace (CC BY 4.0) and measured on the other: right for 98 % at 0 to 2 years and 91 % at 3 to 9. It also says so for 31 % at 10 to 19 and 0.5 to 2.5 % of adults. Among people of 20 and over it differs by group of origin, 0.4 % to 4.5 %, highest for Black faces. For them the app asks more often; it does not group wrongly because of it.
- **Weights:** 10 MB, not in git, fetched from pinned sources with checksums by `models/models.sh`. A component cannot read its own package, so the page hands them over when somebody switches faces on; the server takes only files with the right checksum. To be replaced by the package of data.
- **Not in a published version:** without `PHOTOS_FACES` set while building, the app neither offers nor accepts faces. I saw this by accident on the test server, there is no test for it.
- Only JPEG so far.

### People: what was checked
![People](../../plugins/photos/assets/people.webp)

- Seen in Chromium: switching on, groups appearing by themselves, "Is this the same person?" answered with "Different people", a name given, one picture taken out ("Not this person", 15 became 14), the page at 390 px in dark.
- Tested on a real PostgreSQL: nothing is claimed or stored without consent; switching off deletes faces, groups, names, marks and consent at once and leaves those of others; **whoever switches off while a picture is being looked at keeps nothing**; another person gets for a real group the same answer as for none, at five addresses and for the question; readers of an album see no names in it; a folder taken back and a person who leaves take their faces along; two faces in one picture are never one person; weights with another checksum are refused.
- Not looked at in the browser: switching off, joining two people, hiding, German.
- Not measured: how well a correction carries over to later pictures. A face taken out is kept apart from that person for good (tested).

## HEIC
Of the public sample files whose maker I could tell, a small JPEG lies inside for Xiaomi (1 of 1) and Sony cameras (2 of 2), and for none of Apple (about 5), Samsung (2) and Canon (1). So **most phone pictures in HEIC show a tile that says what they are**, not a picture. The sample is small. Seen in Chromium: Xiaomi and Sony with their small picture and a note, iPhone and Samsung with the tile.

## Step 1: what was checked
On a real server 0.8.2 in Chromium, 10,000 generated JPEG of 1200 x 900.
- **Scrolling**, time between frames for about 5 s at each speed. A frame is 16.7 ms.

| Window | Speed | 95 % of frames | longest | frames over 33 ms |
| --- | --- | --- | --- | --- |
| 1440 x 900 | 1,500 px/s | 16.7 ms | 16.8 ms | 0 of 301 |
| 1440 x 900 | 6,000 px/s | 16.8 ms | 50 ms | 5 of 284 |
| 1440 x 900 | 40,000 px/s | 33.3 ms | 67 ms | 9 of 273 |
| 390 x 844 | 1,500 px/s | 16.7 ms | 16.8 ms | 0 of 301 |
| 390 x 844 | 6,000 px/s | 16.8 ms | 50 ms | 3 of 285 |
| 390 x 844 | 40,000 px/s | 16.8 ms | 50 ms | 2 of 285 |

  At 1,500 px/s every picture is there. At 6,000 px/s and more 82 to 97 % of the cells in sight show the blurred first glance until you slow down. The small window is Chromium at that size, not a real phone.
- **A month:** pulled the bar to June 2022, pictures there in 2.4 s by script. A jump to the middle takes 1.0 to 1.2 s until all pictures stand.
- **50,000:** with 40,000 rows added by hand (no real files behind them) scrolling stayed the same and a page answer took 90 to 370 ms.
- **Reading in:** about 23 pictures a second while other work ran, 10,000 in about 10 minutes.
- Worked by script: folder in and out, archive and undo, download of two as zip, large view with keys, details, a VP9 and an H.264 video, WebP, PNG, GIF, AVIF, two broken JPEG (said to be unreadable, the queue went on). Dark, German and 390 px looked at.
- `acloud-plugin check`: "Everything fits."
- 29 server tests against a real PostgreSQL, 21 of them through the whole app, and 23 tests of page and grid (steps 1 and 2 together).

## Step 2: albums, sharing, earlier years
![An album and who it is shared with](../../plugins/photos/assets/album.webp)

- Choose pictures, add them to an album, rename it, take pictures out, delete it. Share it with people, groups or everyone, to see or to add and take out. Whoever got it can leave it.
- "In earlier years" shows the pictures of the seven days around today from all years before. "Today" is the day where the person lives (tested).
- **An album holds references, no copies.** Each reader sees only pictures whose files they may open. Of the others the app says nothing, not even that there are any. Favourite and archive marks of the owner are not shown to readers.
- Tested: a reader without the files gets no days, count, name, detail, range or download; a stranger gets the same answer for a real album as for none, at eight addresses; a reader cannot change, an editor cannot add pictures of others or share on; taking back the folder empties the album.
- Tried on the real server with two accounts: before the folder was shared in Files the second person saw an empty album with a sentence, afterwards all ten pictures.
- **Each picture is asked for, as you wrote.** The check is one function (`src/open.rs`), ready for `files::still`. An album gives out days, names and the total only of pictures that were checked, 60 at first and more while scrolling. Until the new call is there this costs about 11 ms per picture: reckoned 0.7 s for the first 60, 11 s for a whole album of 1,000. I have not measured it on the server.
- The test of a closed file below a shared folder ties the file to the folder by hand, because the test kit knows no rule that forbids. A real rule on a real server is not tried.
- **The timeline of a person's own folders still asks per folder**, not per picture. A rule that closes a part of an own folder later is not seen there until `files::still` is used.
- The share dialog names the folders of the pictures and leads to them in Files. The app cannot find out who may already see a folder, so it names all of them and does not say which is still missing. Seen in the browser; the link leads to the folder in Files.
- Limit: 1,000 pictures in an album.
- Not checked: groups and "everyone" on the real server, two people changing one album at the same time.

## Not checked or known to be missing
- Deleting. Swiping and zooming with real fingers. Firefox and Safari. A real phone. Real photos of 12 to 48 megapixels in the app.
- A HEIC picture that is cut to size in the file is noted with its coded size.
- Videos have no small picture and are read whole before they play (at most 256 MB).
- The line in the README and in `release-please-config.json` follow when step 1 is finished.

## Needs from the core
1. **Move a file into the bin**, by a person who may. Step 1 asks for it, the files interface has no such call.
2. **A package of data beside an app**, fetched once by the administrator, named with version and checksum, readable from the component in pieces. LaTeX wishes for the same. Until then: read a file of the own package from the component.
3. **A small picture of a file as bytes for the component** (longest side 1024). Saves decoding 48 megapixels in 64 MiB, and brings HEIC wherever the platform can.
4. **Many files at once:** "which of these may this person see", and the folder a file lies in. One question per file costs about 11 ms.
5. **Share files with the people of a thing**, asked by a person who may share them. Without it sharing an album means sharing the folder in Files as well.
6. **An address for a large video in a surface** that loads in parts.
7. **"This app may read all my photos"**, as planned.
8. **Run a model outside the component** (wish of the owner). a.cloud lists ONNX Runtime 1.31.0 for its own embed image; apps have no way to it. Smallest general form: `models::run(model, inputs) -> outputs`, where the model is a file of the package of data (2) with a checksum, tensors go in and out, the server runs it natively with its own limits on time, memory and how many at once, and it does not count as fuel of the app. Nothing leaves the server. It would make finding faces about 15 times and telling them apart about 1.3 to 3.8 times quicker (numbers above), save about 3 MB of component, and serve OCR in Documents too. Open for you: a model file is untrusted input for a native library, so perhaps only signed packages, in a process of its own. If it comes, only `src/eyes/net.rs` changes here.
9. **A timer is missed in the running part.** In `crates/acloud/src/service/runner.rs`, `turn` works out the next timer before the ready tasks run, so a pause begun right after the answer of a step is not seen and the worker sleeps until something else happens. Smallest repair: work it out after the loop. The app no longer depends on it: a new file now appears after 1.1 to 1.9 s.
10. **Say in the log why a running part ended**, at least "over the computing limit".

## Needs from the kit
- `surface.preview(file, { size })`: the large view loads the whole file today.
- `build.sh` lists the apps by name (`apps=…`); `photos` has to be added by the lead.

## Next
`files::still` as soon as 0.8.4 is there, then what is left of step 1.
