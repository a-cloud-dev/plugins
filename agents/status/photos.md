# Photos: status

Branch `app/photos`. Written 29 December 2026 after the proof, most of step 1 and step 2.

| Step | State |
| --- | --- |
| Proof of the models | decided for faces and the picture side of search; the German and English word side is still being trained |
| 1 See everything | usable; deleting is missing because the platform has no way for it (see Needs) |
| 2 Albums and sharing | usable; a shared picture needs its file shared in Files too (see Needs) |
| 3 People, 4 Search, 5 Map | not started |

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
| Words, German and English | own small text model taught by PE-Core | in training | about 13 MB planned |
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

These use the original English text model. It is large and knows no German. The own text model after 2,000 of 2,746 steps reaches .441 / .743 / .847 in English and .430 / .723 / .817 in German: behind the English original, still learning, and not yet made small (8 bit).

### Time and memory
wasmtime 48, one thread, this machine with other work beside it:

| | ms | fuel | largest piece | memory |
| --- | --- | --- | --- | --- |
| YuNet, 640 px | 224 | 2.1e9 | 0.52e9 | 43 MiB |
| SFace, per face | 189 | 1.9e9 | 0.29e9 | 24 MiB |
| PE-Core S, both parts | 870 | 11.1e9 | 0.54e9 | 30 MiB |

A step may use 1e9 fuel and 64 MiB, so every model is cut into pieces that fit. **Reckoned, not run:** about 1.3 s of computing per picture with one face; at the allowed half core about 2.6 s, so 7 hours for 10,000 pictures. I have not run the models inside the app, nor measured how quick the server stays meanwhile.

In Chromium, one thread: YuNet 126 to 203 ms, SFace 113 to 443 ms, first part of PE-Core 181 to 384 ms, depending on runtime and format. No big gain, so no second way. ONNX Runtime Web is 14.8 MB of wasm, `rten` about 3 MB. `tract` 0.23 is out: built the same way it is 21.5 MB of wasm, and a component may have 8 MiB. I did not measure its speed.

JPEG over about 20 megapixels does not decode within one step.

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
- "In earlier years" shows the pictures of the seven days around today from all years before. "Today" is the day in UTC.
- **An album holds references, no copies.** Each reader sees only pictures whose files they may open. Of the others the app says nothing, not even that there are any. Favourite and archive marks of the owner are not shown to readers.
- Tested: a reader without the files gets no days, count, name, detail, range or download; a stranger gets the same answer for a real album as for none, at eight addresses; a reader cannot change, an editor cannot add pictures of others or share on; taking back the folder empties the album.
- Tried on the real server with two accounts: before the folder was shared in Files the second person saw an empty album with a sentence, afterwards all ten pictures.
- **A mistake found by measuring:** asking the platform about one file takes about 11 ms, so an album of 1,000 pictures took 11 s. Now each folder is asked once and the answer takes about 0.1 s. This rests on rights in Files only adding up on the way down, which I read in `share_bits_at` and `docs/iam.md` of a.cloud.
- Limits: 1,000 pictures in an album. Of files shared one by one, not through their folder, at most 60 are checked and shown per album.
- Not checked: groups and "everyone" on the real server, two people changing one album at the same time.

## Not checked or known to be missing
- Deleting. Swiping and zooming with real fingers. Firefox and Safari. A real phone. Real photos of 12 to 48 megapixels in the app.
- HEIC has no small picture, and the large view says "This browser cannot show the file" with a download (seen in Chromium). A HEIC picture that is cut to size in the file is noted with its coded size.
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

## Needs from the kit
- `surface.preview(file, { size })`: the large view loads the whole file today.
- `build.sh` lists the apps by name (`apps=…`); `photos` has to be added by the lead.

## Next
Finish the text model and fit the package below 50 MB, then step 3, people.
