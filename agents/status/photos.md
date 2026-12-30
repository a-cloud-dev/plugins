# Photos: status

Branch `app/photos`. Written 30 December 2026. The branch pins the SDK of a.cloud 0.8.4 (421c95c) and needs that server. The marks for people who are gone are in: an album stays for those it was shared with, everything else of the person goes.

| Step | State |
| --- | --- |
| Proof of the models | decided for faces and the picture side of search; the word side is trained and **not good enough to show** |
| 1 See everything | usable, deleting too, picture by picture |
| 2 Albums and sharing | usable; a shared picture needs its file shared in Files too (see Needs) |
| 3 People | usable, off until a person switches it on; see "Ready for a first release" |
| 4 Search | by person, day, camera, place, folder and file name: usable. Duplicates and almost the same pictures: usable |
| 5 Map, small corrections | turn, crop, light and colour, the map: usable |

![Timeline at 1440 px](../../plugins/photos/assets/timeline.webp)
![Large view](../../plugins/photos/assets/large.webp)
![Phone, dark, German](../../plugins/photos/assets/phone.webp)

## What people do most, in order
My reading of the public documentation of Immich and Google Photos, not a survey.
1. Look at the newest pictures. 2. Go to a time ("summer 2022"). 3. Open one, swipe on, zoom. 4. Find a person. 5. Find by a word. 6. Send or download a few. 7. Share an album. 8. Clean up: delete, archive, duplicates. 9. Look back at the same day years ago. 10. See where it was.

## Measured against Immich and Google Photos
From their public documentation as I know it; Immich's list of functions looked up on 30 December through a search only, not page by page. By how often people need it, which is my judgement.

| Function | Here | If not |
| --- | --- | --- |
| Timeline of all pictures and videos, jump to a month | yes | |
| Large view, swipe, zoom, play a video | yes; videos load whole | parts of a video: needs the core (6) |
| Phone pictures in HEIC | partly, see HEIC | |
| Upload from the device | yes, into a chosen folder | |
| Upload by itself from the phone | no | belongs to the phone app of the cloud |
| Find people | yes, off until each person switches it on | |
| Search by what is in the picture | no | later, quality too low |
| Search by person, day, camera, place, file name | yes | |
| Favourites, archive | yes | |
| Delete, bin | yes, one picture at a time, with "Undo" | several at once: needs the core (1) |
| Albums, shared albums | yes; the file has to be shared too | needs the core (5) |
| Download, several as a zip | yes, 100 files and 400 MB at most | |
| The same week in earlier years | yes | |
| Folders | yes | |
| Details of a picture | yes | |
| Change date, place or description | no | later; would have to be written into the file |
| Turn, crop | yes, for JPEG, PNG and WebP, as a new version of the file | HEIC |
| Light and colour | yes: brightness, contrast, colour, warmth, for the same files | an automatic one, filters |
| Map | yes: land, borders, countries, towns; no streets | streets need map data from outside or a choice of the administrator |
| The same picture twice, almost the same | yes; almost the same only for JPEG | |
| Pictures with similar content ("more like this") | no | later, needs the picture model |
| Link for people without an account | partly: "Share" of the file | an album as a link: later |
| Comments and hearts in an album | no | later |
| All pictures of a partner in my timeline | partly: pick their shared folder | |
| Several shots as one stack, live photos | no | later |
| RAW | no | later, only the small JPEG inside |
| Slide show | no | later |
| Locked folder | no | left out: rights and encryption belong to Files |
| Books, prints, film from pictures | no | left out: needs outside services |

## Files is the one place
![A folder of Files in Photos](../../plugins/photos/assets/folder.webp)

- **A folder has a page of its own** with "Show in Files"; so has every picture in its details, which is the way to delete until the core has one.
- **Upload** ("Add", "Upload photos"): the person chooses one of their folders or another one in Files. The last one is first next time. Nothing is overwritten, a taken name gets a number. Folders that may only be read are not offered.
- **An album is saved to a folder** as copies. What is already there with the same content is left out, so a second try does nothing twice.
- Tested: nobody stores a picture they may not see, or into a folder they may only read; a folder of somebody else answers as none.
- Seen in Chromium: two pictures uploaded into a folder, an album of three saved, saved again with nothing new.
- Not checked: large videos (a copy runs through the app and has 25 s), an album of hundreds, dropping files onto the page (not built).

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
| Sign-in page meanwhile, 1,351 calls | middle 4.8 ms, 95 % within 8.0 ms, longest 43.5 ms. At rest, measured later on another run with 445 calls: middle 5.9, 95 % 7.8, longest 18.4. So no difference in the middle that I can measure; the longest wait is longer |
| Processor and memory of the server at the end | 118 % of one core, 87 MiB |

- **A mistake the real run found:** finding faces took 1.5 to 1.6e9 fuel in one piece, over the limit of 1e9, so the running part ended at every picture. It is now six pieces of at most 0.46e9, with the same result to the bit. The server wrote nothing about it into its log; I found it with wasmtime and the same limits.
- Large photos, in my test program and not in the app: 12 megapixels unfold in 25 pieces with 1.9e9 fuel, 48 megapixels in 49 pieces with 7.0e9, at most 34 MiB.
- **The same models outside the component,** ONNX Runtime 1.32, one thread, against `rten` in wasmtime: finding 9 ms against 151 ms (the 151 include about 10 ms of preparing the picture); telling one face apart 39 ms with the full weights and 112 ms with the 8 bit ones, against 147 ms.
- **Grouping in the app's own code,** the same NASA faces in four random orders: 92 to 96 % of a person in the main group, groups 93 to 95 % pure, 1.4 to 1.5 groups per person. The names still come from AuraFace, not from a person who checked.
- **Small children are not grouped by the app itself.** A small sum over the face numbers says "child", learnt from one half of FairFace (CC BY 4.0) and measured on the other: right for 98 % at 0 to 2 years and 91 % at 3 to 9. It also says so for 31 % at 10 to 19 and 0.5 to 2.5 % of adults. Among people of 20 and over it differs by group of origin, 0.4 % to 4.5 %, highest for Black faces. For them the app asks more often; it does not group wrongly because of it.
- **Weights:** 10 MB, not in git, fetched from pinned sources with checksums by `models/models.sh`. They lie in the package and the component reads them from there; the page no longer hands them over.
- **The switch at building time is gone** (30 December). In its place a test holds that a new person has faces off and that nothing is claimed or stored before they agree, also not by the job at night.
- Only JPEG so far.

### People: what was checked
- Seen in Chromium: switching on, groups appearing by themselves, "Is this the same person?" answered with "Different people", a name given, one picture taken out ("Not this person", 15 became 14), the page at 390 px in dark.
- Tested on a real PostgreSQL: nothing is claimed or stored without consent; switching off deletes faces, groups, names, marks and consent at once and leaves those of others; **whoever switches off while a picture is being looked at keeps nothing**; another person gets for a real group the same answer as for none, at five addresses and for the question; readers of an album see no names in it; a folder taken back and a person who leaves take their faces along; two faces in one picture are never one person; weights with another checksum are refused.
- Not looked at in the browser: switching off, joining two people, hiding, German.
- Not measured: how well a correction carries over to later pictures. A face taken out is kept apart from that person for good (tested).

## HEIC
**A device that can show a picture makes its preview.** When a HEIC, AVIF or video comes into sight and has no preview, the browser tries to draw it. If it can, it sends a JPEG of 1600 px at most, and the server keeps it with the file through `set_preview`, so Files and everybody else who may see the file have it too. For a video it is the first picture that is not black, taken when somebody opens it.

- **Who may hand one in:** only for a picture in the own timeline, only with the right to change the file, only for the content the app read. From all others nothing is sent on, quietly. Whoever may change the file could replace it anyway, so a wrong preview gives them nothing new. JPEG, PNG, WebP and GIF take none, the cloud draws those itself. Each of these has a test.
- Seen in Chromium with **AVIF and a VP9 video in the place of HEIC**, because Chromium shows no HEIC: the preview was made, kept, and there after loading again. **Not seen in Safari**, I have none.
- **For people without such a device:** a HEIC of Xiaomi or Sony shows the small JPEG inside (1 of 1 and 2 of 2 public samples). iPhone (about 5), Samsung (2) and Canon (1) have none: a tile until somebody who may change the file sees it once in Safari. A folder that is only shared for reading is not enough.
- **Question to you:** what does the phone app do on upload? A preview made there would close the rest, also for pictures nobody has looked at yet. Safari may also turn HEIC into JPEG when a person uploads; I do not know when.
- Faces are still looked for in JPEG only.

## Search
![Search](../../plugins/photos/assets/search.webp)

- **One field, all together:** "Canon Munich", "Anna Sommer 2022", "Videos 12.3.2025". German and English, with or without accents: years, months, seasons, days, today, video, photo, favourites; everything else is looked for in person, place, camera, lens, file name and folder, and all words have to fit. A person called May wins over the month. Archived pictures are found too.
- **While typing** the field offers people, albums, folders, places and cameras; choosing one leads there.
- **Places without asking anybody:** the app carries 31,850 places (GeoNames, CC BY 4.0) with names in English and German. A position gets the nearest place within 40 km, larger towns reach further. **For you: the data is 0.9 MB in git**, because GeoNames has no fixed versions to fetch; the component grew from 6.6 to 7.8 MB with it, and 8.4 MB (8 MiB) are allowed. **That leaves little room**; the next larger part needs the package of data (Needs 2).
- **In the search of the whole cloud** an album is found by its name, by those who have it. Single pictures are not in there: their names are found through Files already, and places and people should not leave the app.
- Tested on a real PostgreSQL: another person finds nothing of my pictures, places, cameras, folders, people or counts, neither by searching nor in the offers; after a folder is taken back its pictures and places are found no more; names somebody else gave are not found; an album is found in the cloud only by its people, and no more after it is renamed or deleted.
- Seen in Chromium: 33 pictures with made-up positions and cameras, offers, keyboard, nothing found, details with the place, 390 px dark in German.
- **Time with 50,028 pictures** (49,995 of them rows added by hand), whole answer of the server, six calls each, other work on the machine:

| | ms |
| --- | --- |
| all photos, no search | 104 to 163 |
| "München", 9,096 found | 157 to 185 |
| "Canon summer 2023" | 104 to 125 |
| nothing found | 141 to 168 |
| five single letters | 199 to 283 |

  My first version took 750 to 2,500 ms: PostgreSQL translated the query into machine code each time (JIT), which took longer than the search itself, 26 to 37 ms (see Needs 14).
- Not checked: people in the search in the browser (tested on the server only), the search of the whole cloud in the browser, how often the nearest place is the wrong one. A village below 15,000 people gets the name of the next town.

## Turn and crop
![Turn and crop](../../plugins/photos/assets/crop.webp)

- **In the large view**, the pencil: turn left and right, a frame to pull, free or as it is, square, 4:3, 16:9. With the mouse, a finger or the keyboard (arrows, with Shift in larger steps). It is offered only for own pictures in folders Photos may change.
- **Saved as a new version** of the same file, so the old one stays in the versions in Files. "Undo" saves the old content again. If somebody changed the file meanwhile, nothing is overwritten.
- **Turning a JPEG alone costs no quality:** only the turn noted in the file changes. Seen on the real server: every point of the picture is the same as before, and after "Undo" the file is the same byte by byte.
- **Cropping writes the picture anew** (JPEG and WebP at quality 92, PNG without loss). Camera, date and place of a JPEG stay. The small picture inside the file and the notes of the camera maker are emptied, because they may still show what was cut off.
- The browser does the work, the component has no writer of pictures. It is now 7.98 MB of 8.39 allowed.
- **Time** in Chromium on the test server: turning a picture of 2.8 megapixels was saved after 0.26 s, turning and cropping one of 12 megapixels after 0.42 s. Measured once each, server and browser on the same computer.
- Tested: only pictures of the same kind are taken, broken ones are refused, who may only read cannot do it, the picture of somebody else and an unknown one get the same answer; favourites and dates stay.
- **What a person should know:** what was cut off is still in the older version in Files.
- Not possible: HEIC, videos, moving PNG and WebP. PNG and WebP lose what is noted inside them, such as the camera; Photos keeps the date.
- Not checked: Safari and Firefox, real phones, pictures over 12 megapixels, pictures with wide colours (they may become a little paler). A browser that cannot hold the picture says so and saves nothing.
- **Repaired: two open windows of one person.** They shared what is in sight, so in one of them the large picture or the pencil could be missing: 6 of 12 times when two windows were turned at once. Each window now has a mark of its own in the address (`?w=`), given when the page opens, and the last 20 per person are kept. Afterwards 0 of 18 were missing, also with a third window that cropped at the same time. Back, forward and reload work as before. Opening a page costs one more short request, 7 ms on the test server. Left over: who duplicates a tab in the browser, or opens a copied address, shares the mark with the first window until the next page is opened. Other people see nothing by it, which is tested.

## Light and colour
![Light and colour](../../plugins/photos/assets/light.webp)

- In the same tool, under "Light": brightness, contrast, colour and warmth, each from -100 to 100, together with turning and cropping in one save. "Reset" sets all four back. Saved like a crop: a new version, with "Undo".
- Black stays black and white stays white, whatever is set, and what was lighter is never darker afterwards (tested for all ends and the middle of the controls).
- **Checked against a second computation** in Python, on the files as saved by the server: on average 0.73 of 255 apart for a JPEG of 12 megapixels, 0.39 for a PNG. The rest is rounding and the writing as JPEG.
- **Time** in Chromium on the test server: the picture followed a control in 17 to 23 ms, 12 megapixels were saved after 0.51 s. Measured once, server and browser on the same computer; a phone will be slower.
- Any change of light writes the picture anew, also a JPEG that is only turned besides.
- Not there: an automatic setting, filters, only a part of the picture. Not checked: other browsers, real phones, wide colours, how the ends of the controls please other eyes.

## The map
![The map](../../plugins/photos/assets/map.webp)

The positions in this picture are made up.

- **Pictures close to each other stand together** with their number. A click comes closer until they part; pictures at one place, or a single one, open. The button at the top shows everything in sight as a timeline of its own, with all its functions. "Back" leads to the same part of the map. The details of a picture have "Show on the map".
- **Nothing is asked from outside**, neither by the server nor by the browser. Land and borders are Natural Earth (public domain), drawn in the browser; towns are the GeoNames the search already carries; names in English and German.
- **What that means when one comes very close:** below a town there is only its name, the coast and a scale. No streets, rivers or lakes. Streets would need several GB of map data or a service from outside; that would be a choice of the administrator, off at first.
- **Privacy, tested on a real PostgreSQL:** another person sees no picture, number, extent or name of a place, also not with the address of my map or the number of my picture; after a folder is taken back its places are gone; archived pictures leave the map. In the address of the shown pictures the four edges of the part stand, only on the own server.
- **With 50,022 pictures** all over the world: 0.06 to 0.3 s for each answer of the server, up to 258 groups at once. The first pictures stand after about 1 to 1.4 s with 33 pictures. Loading the fine coast blocks the page once for up to 0.4 s. One run each, server and browser on the same computer.
- **Found while measuring:** a.cloud ends a surface that sends too many messages at once; about 100 small pictures did it. They are asked for one after the other now, with a test. Lines across the whole map where Russia and Fiji cross the 180th degree: repaired, with a test.
- **For you:** Natural Earth draws borders as they are controlled, not as every state sees them (Crimea, Western Sahara, Kashmir). Countries are named by the browser. If the owner wants no borders, it is one line.
- **Size:** the part of the map in the page 0.95 MB, the fine coast 3.7 MB (1 MB compressed). It does not lie in git, `places/coast.sh` takes it from the pinned npm package and checks it; without it the map is only coarser. The component is 8.13 MB as a test build and **6.63 MB as built for a package**, of 8.39 MB; an earlier version of this file named only the first number.
- New packages: `leaflet` (BSD-2), `geojson-vt`, `topojson-client`, `world-atlas` (ISC).
- Seen in Chromium with mouse, wheel and keyboard, 1440 px light in English and 390 px dark in German. The browser asked no other address than the own server.
- Not checked: Safari, Firefox, real phones, pulling with two fingers, a screen reader. The names of towns can lie behind a picture.

## Duplicates
![Duplicates](../../plugins/photos/assets/duplicates.webp)

- **Two kinds, side by side:** "exactly the same" (every byte, any kind of file, videos too) and "almost the same" (smaller, sent on, saved again, or the next shot of a series). The best stands first: most pixels, then the larger file, then the favourite, then the shorter name.
- **What a person can do:** keep the best, keep only this one, keep all, or tidy up all exact copies at once. The others go to the **archive**, nothing is deleted, and every step has "Undo". Once the core can move a file into the bin (Needs 1), this is the place for it. Who keeps all is not asked again until another copy comes.
- **How:** 64 bytes per JPEG, made in the background after the timeline is complete: where it gets lighter from field to field, and 16 colours. Files of the same size are added up with SHA-256, in parts of 4 MB. No model, nothing to deliver. The component is now 7.95 MB of 8.39 allowed.
- **Measured** on 474 NASA pictures and copies I made of them, with the same rule written in Python, not with the app's own code:

| Copy | recognised |
| --- | --- |
| 1600 px, quality 80 | 99.8 % |
| 1024 px, quality 60, as messengers send it | 98.7 % |
| 320 px, quality 40 | 97.0 % |
| 1.5 % cut off on every side | 67.5 % |
| made black and white | 78.9 % |
| made a quarter lighter | 11.8 % |

  Among the 474 pictures themselves it named six pairs: five were the same picture, one was two shots of the same scene. No wrong pair. Edited copies are often missed, on purpose: the first rule without colour took a galaxy and a person in front of a lamp for the same. I chose the limits on these same pictures, so on others it may do worse.
- **Time:** the page took 0.47 to 0.56 s with 50,024 pictures (50,000 rows added by hand, 999 of them twice), 0.04 s with 24. 28 pictures, among them one of 12 and one of 19 megapixels, were compared in about 3 s.
- Large files on the real server: JPEG of 12 and 19 megapixels work; two videos of 70 MB are the same, a third with one other byte at the end is not. Parts of 12 MB went over the computing limit, 8 MB passed, so I took 4.
- Tested on a real PostgreSQL: nobody hears that somebody else has the same picture, not by groups, counts or tidying up; pictures of others and unknown ones get the same answer; a folder taken back leaves no group; a changed file is compared anew.
- Seen in Chromium: all buttons with "Undo", details, German, dark, 390 px.
- **Not recognised as almost the same:** PNG, WebP, HEIC and videos (only exact copies), JPEG over 20 megapixels without a small picture inside, and a progressive JPEG of 12 megapixels, which is too much for one step. The last one also has no first glance in the timeline. That was so before.
- Limits: 30 groups on the page, the next follow; 50 pictures in a group; the first 10,000 pictures that have a copy.
- Not checked: real series from a phone, real messenger copies, thousands of real duplicates.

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
- **Each picture is asked for, as you wrote**, in one function (`src/open.rs`). `files::still` answers for up to 500 files at once, but only for folders the person gave to the app themselves. For a reader of somebody else's album it names nothing, although the file is shared with them, so the app asks for those files one by one as before: about 11 ms each, reckoned 0.7 s for the first 60 and 11 s for a whole album of 1,000 (see Needs, 4). Not measured on the server.
- The test of a closed file below a shared folder ties the file to the folder by hand, because the test kit knows no rule that forbids. A real rule on a real server is not tried.
- **The timeline of a person's own folders asks per file too** since `files::still` is in, see "Ready for a first release".
- The share dialog names the folders of the pictures and leads to them in Files. The app cannot find out who may already see a folder, so it names all of them and does not say which is still missing. Seen in the browser; the link leads to the folder in Files.
- Limit: 1,000 pictures in an album.
- Not checked: groups and "everyone" on the real server, two people changing one album at the same time.

## Not checked or known to be missing
- Deleting inside the app. Swiping and zooming with real fingers. Firefox and Safari. A real phone. Real photos of 12 to 48 megapixels in the app.
- A HEIC picture that is cut to size in the file is noted with its coded size.
- A video has a small picture only after somebody opened it, and is read whole before they play (at most 256 MB).
- The line in the README and in `release-please-config.json` follow with `app/photos-ready`.

## Needs from the core
0. **Tell closed from deleted, and a disabled account from both.** `NotFound`, `granted` and `folder.withdrawn` are the same for a rule, a folder taken back and a deleted file. Smallest form: a reason in the event (`closed`, `taken_back`, `deleted`), or `Denied` for the running part when the file still exists.
1. **Several files into the trash at once.** `FileActions` does it for one file, with one question each. For a cleaning up of duplicates or a choice in the timeline it takes a list of nodes (say 500), one question with the number, one "Undo". And an event for the page when it happened: today the app has to ask every two seconds while the details are open, since `file.removed` came after about 30 s.
2. **Large files beside an app**: files in the package came with 0.8.4 and the weights of the faces use it. A package of its own, fetched once, is still wished for the search by content, which would pass 50 MB.
3. **A small picture of a file as bytes for the component** (longest side 1024). Saves decoding 48 megapixels in 64 MiB, and brings HEIC wherever the platform can.
4. **Many files at once:** `files::still` does it for the folders of the person. Missing: the same for files that others shared with the person, in the album of an app. Smallest form: `still` also names files of ids the plugin holds which lie in a folder somebody else gave to the app and which this person may open, exactly as `files::get` answers them. If the real server does that already, only the test kit differs.
5. **Share files with the people of a thing**, asked by a person who may share them. Without it sharing an album means sharing the folder in Files as well.
6. **An address for a large video in a surface** that loads in parts.
7. **"This app may read all my photos"**, as planned.
8. **Run a model outside the component** (wish of the owner). a.cloud lists ONNX Runtime 1.31.0 for its own embed image; apps have no way to it. Smallest general form: `models::run(model, inputs) -> outputs`, where the model is a file of the package of data (2) with a checksum, tensors go in and out, the server runs it natively with its own limits on time, memory and how many at once, and it does not count as fuel of the app. Nothing leaves the server. It would make finding faces about 15 times and telling them apart about 1.3 to 3.8 times quicker (numbers above), save about 3 MB of component, and serve OCR in Documents too. Open for you: a model file is untrusted input for a native library, so perhaps only signed packages, in a process of its own. If it comes, only `src/eyes/net.rs` changes here.
9. **A timer is missed in the running part.** In `crates/acloud/src/service/runner.rs`, `turn` works out the next timer before the ready tasks run, so a pause begun right after the answer of a step is not seen and the worker sleeps until something else happens. Smallest repair: work it out after the loop. The app no longer depends on it: a new file now appears after 1.1 to 1.9 s.
10. **Say in the log why a running part ended**, at least "over the computing limit".
11. **A picture out of Photos wherever a file is chosen:** the file picker of the cloud could offer views of apps ("Photos: newest, albums, people") beside the folders. Smallest form: an app names a list of its own files by a word, the picker shows it, the file is given as always.
12. **Buttons for other apps**, once there is a general way: Photos would offer "Send by mail", "Send in a chat" and "Put on a page" for chosen pictures, and take "Add to an album" for a picture in Files, Chat or Mail.
13. **Files sent to a request in the test kit.** `pages::files()` is always empty in a test, so taking an upload is tested one step below the address.
14. **PostgreSQL without JIT for apps** (`jit = off` for their role). A query that is guessed to be expensive is translated first: 0.03 s became 0.5 to 0.9 s here. I wrote mine so that it stays below the limit, but every app with a larger list can run into it.

## Needs from the kit
- An icon for a place, one for a map and one for a camera; the app uses a flag, an arrow and an eye.
- `surface.preview(file, { size })`: the large view loads the whole file today.
- **`build.sh`, `engine_of_app`:** Photos needs `models/models.sh` and `places/coast.sh` of `plugins/photos` before tests and package, as Office has its engine. Without it `data/` is empty and the build stops.
- `build.sh` lists the apps by name (`apps=…`); `photos` has to be added by the lead.

## The sign of the app
Taken unchanged from `agents/icons/photos.svg`. The four pictures of the catalog are made anew with it and show the app as it is delivered, without people. The other pictures in this file are older and still show the sign before.

## Ready for a first release
Branch **`app/photos-ready`**, on the newest `main` (71442e67). Version 0.1.0, needs **a.cloud 0.8.4**.

**In it:** timeline, large view, favourites, archive, earlier years, albums and sharing, people by their faces (off until a person switches it on), search by day, place, camera, folder, name and person, duplicates, map, turning, cropping, light and colour, storing and downloading. German and English, light and dark, phone and desktop.

**Not in it:** deleting (done in Files), search by what is in a picture, videos that load in parts. HEIC needs one device that can read it. All in `docs/limits.md`.

**For you to do:** `sdk.commit` is raised to 421c95c in this branch as you wrote, which concerns the other apps too; I ran only the tests of Photos. `build.sh` needs `photos` in `apps` and, in `engine_of_app`, `models/models.sh` and `places/coast.sh` of `plugins/photos`. The line in the README and the entry in `release-please-config.json` are in.

**Checked on a real server of 0.8.4**, 30 December, 387 pictures of NASA:

| What | Result |
| --- | --- |
| Pick a folder, faces with the weights from the package | works |
| The hourly look | leaves all 387 where they are |
| A rule of the administrator that closes Files | everything gone from all pages at once; the marks of the server follow after 4 s or, another time, not within 25 s |
| The rule is lifted | all 387 pictures, 9 favourites, all faces and names back, in under 20 s |
| Answer of a page, five times each, while faces are looked for | timeline 148 to 268 ms, people 59 to 140 ms, the others 51 to 91 ms |
| Console on six pages | no errors |

**Fault found and repaired:** "delete only on `NotFound`" is not enough. When a rule closes a folder, the server answers `NotFound` to the running part, leaves the folder out of `files::granted` and tells `folder.withdrawn`, exactly as for a deleted one. The app then deleted all pictures it knew, with favourites, faces and names, within seconds; a rule set by mistake was enough. Now whatever is missing is hidden at once, kept for 30 days and deleted by the job at night, or comes back by itself. **Every app that deletes on these signs has the same fault.** The 30 days, for faces too, were decided by the owner on 30 December. Taking a folder out inside Photos, switching faces off and deleting an account still delete at once.

**Not tested:** a rule for one folder only (the page of the rules offers only all of Files), a file closed inside a shared album on the server, how long `files::still` takes for many thousand files, a real night, a deleted account on a running server, Safari, Firefox, real phones, two fingers, small children, an update from an older version (there is none).

## How it came there
Both parts that waited for 0.8.4 are built: 51 and 70 tests in Rust on a real PostgreSQL, 64 of page and surfaces, all pass; "Everything fits."; the package is 11.6 MB with the weights in it.

- **Files closed later.** Before a page of the timeline, an album, a search, the map, the people, the duplicates or the search proposals is answered, every file on it is asked for with `files::still`. If one is closed, all files of the person are asked for and the page is made anew without the closed ones, counts and days included.
- **Once an hour** the permanent part asks for all files in portions of 500 and marks what is closed, so that counts are right even if the closed file is not on the page. Until then, up to an hour, a count or a day out of sight can still include it. That stands in `docs/limits.md`. Marks and corrections are kept, in case the file is opened again.
- Tested by a file that is gone in Files without the app having been told: eight addresses say nothing of it, neither name, count, day, place, person nor proposal. The test kit knows no rule that forbids; on the server one was tried, see above.
- **Weights from the package**, with a test that compares their checksums. The table, the address and the code of the page that handed them over are gone.

Done on `app/photos`, 30 December:
- **Settings of the administrator:** forbid faces for the whole cloud; go through many photos "at any time" or "only at night", with the hours. Forbidding hides them everywhere at once and deletes them in the following night, so that a wrong click can be taken back. Decided by the owner on 30 December: it stays that way.
- **Only at night** means pictures that were there when somebody switched faces on, and folders gone through for the first time. The hours count in the time zone the person had when they switched it on. Dates and previews are still read at any time, since the timeline needs them.
- **The job at night** (03:20) goes through all folders again, puts back up to 500 pictures that broke off, each with one more try, and wakes the counting of the groups. It reckons nothing itself.
- **Where the models come from** stands on the page that asks and in `docs/faces.md`; `docs/limits.md` names what the app cannot do; the licence list has the models, FairFace, GeoNames and the coasts.

Looked at with 384 NASA pictures, German, 390 px, dark, a finger as pointer:

| What | Result |
| --- | --- |
| Name two people, join them | 10 and 5 pictures became one person with 15, the name stayed |
| Hide, show everybody, show again | as expected |
| Take a picture out | gone from the person, with a note |
| Switch off while pictures are looked at | consent, faces, people and marks all 0 at once, and still 0 after 6 s; the pictures stay |
| Only at night, by day | 384 pictures wait, one new picture was looked at within 20 s |
| Forbidden | "People" gone from the side, its page "not found" |

By test on a real PostgreSQL: a picture taken out and one like it that comes later both stay away from the person; a joined person gets later pictures of both; an account that is deleted leaves no row; names are not in the search of the cloud. The app offers no tools to assistants at all, so there is nothing they could ask.

- **The package can be built:** `acloud-plugin package` gives 11.6 MB with weights and coasts. It stopped at first, because `rten` and `thumbhash` carry no licence text; the texts are in now, from PyPI and from the repository of the author.
- **Mistake found:** after new pictures were read, nobody told the search for faces. On the server it slept until somebody opened the page (point 9 of the needs). Repaired; the test kit wakes by itself and cannot show it, the running server did.
- **Limit:** if two groups are joined that look completely different, later pictures may start a group of their own again.
- Not checked: that the pass really runs in a night on a real server (the hours are tested with the database only), a deleted account on a running server, Safari, Firefox, real phones, small children.

## Deleting (the owner wants it in the first version, 30 December)
The details of a picture offer "Move to trash" of a.cloud: in the timeline, albums, people, map and duplicates. The app itself cannot delete anything. Seen on the server of 0.8.4 with "Undo", in English at 1440 px and in German, dark, at 390 px:

| What | Result |
| --- | --- |
| Out of sight after the question is answered | 0.6 and 1.0 s; the view goes on to the next picture and the details with it |
| "Undo" | back in 0.65 and 0.71 s, favourite and faces still there |
| Taken out of the trash in Files | back with everything |

- **Repaired on the way:** whoever moved on with the details open still saw the details of the picture before, and would have shared, renamed or deleted that one. Now they follow.
- The page asks every 2 s whether the picture is still there, only while its details are open; tested that this tells a stranger nothing and changes nothing for them.
- An AVIF picture that was in the trash has lost its preview; the first device that opens it makes it again, with a 404 in the console that once.
- Not tried: deleting from the page of duplicates and from a shared album, in somebody else's folder with the right to change it, real phones.

## After the reading of ab0b6add (30 December)
All nine points are done, on `app/photos-ready` as 98ab3511, together with deleting and the repair of the details, merged with the newest `main`. Eight new tests fail on the code before and pass now; the one for point 4 tests a new function and could not run on the old code. Rust 54 + 78 tests, page and surface 64.

| Point | Now | Seen on the server of 0.8.4, 387 pictures |
| --- | --- | --- |
| 1 deleted subfolder | its row is dropped; a failing walk is logged and tried again a minute later, the others go on | a folder deleted right after 60 files went in; the next file was there after 24 s, no walk left |
| 2 above 5,000 | pages of 5,000; the pairs "not the same person" are read in pages too | tested with 8,192 rows, not on the server |
| 3 shared folder taken from one of two | the folder and each page of files are asked for the person; also before reading, comparing, looking for faces and before faces are stored; a change of the file no longer brings it back for somebody else | with one person only; two people only in the tests |
| 4 failure of the storage | handed back, the tries count, the night tries again; 256 MiB is in `docs/limits.md` | not provoked |
| 5 names and "Not this person" | a face found again in the same picture, by likeness and place, keeps its person | the only picture of a named person replaced by a cropped one: name kept |
| 6 disabled account | the days start again every night while no folder of the person can be opened | account disabled: 388 of 388 hidden; enabled: all back with favourites. The night itself only in the tests |
| 7 other ending | hidden, comes back; the question names albums, faces and names | tested only |
| 8 walks | one at once, the next after a minute; unchanged pictures are not written | 60 files in a row: 1 walk |
| 9 `people.webp` | taken out | |

- **What point 6 means:** the app cannot tell a disabled account from a person who deleted or closed all their folders. For such a person nothing is deleted after 30 days, faces and names included. It stays out of sight, until they switch faces off, take the folder out of Photos, or their account is removed. Needs 0 would solve it.
- `source` has one more column (`begun`). Not released yet, so the first migration was made anew.

## Next
Your second reading of `app/photos-ready`. Then what comes out of the list "Not tested".

