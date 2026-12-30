# Photos

All photos and videos of a person on one timeline. The files stay in Files; this app is a view and an index over them. In English and German.

## What is where

| Folder | Content |
| --- | --- |
| `src/sources.rs` | the folders a person picked, and who may still see them. Everything the app knows of files comes through here and `src/walking.rs`, so another source can take their place |
| `src/walking.rs` | goes through the folders page by page and notes what is there |
| `src/following.rs` | what happens when a file changes, moves, goes or is no longer shared |
| `src/indexing.rs` | reads one file at a time in the background, gives up on a file after three tries |
| `src/reading.rs`, `src/movie.rs`, `src/days.rs` | date, size, camera and place from a picture or a video |
| `src/glance.rs` | the blurred first glance of a picture, about 25 bytes |
| `src/timeline.rs`, `src/sight.rs` | the days with their counts, and the pictures of the part in sight |
| `src/narrowing.rs` | the one condition behind every view of the own pictures, the search included |
| `src/asking.rs`, `src/finding.rs`, `src/fold.rs` | what the words of a search mean, what is offered while typing, and words without accents |
| `src/atlas` | the name of the place for a position, from a file inside the app; nothing is asked outside |
| `src/seeking.rs` | the names of albums in the search of the whole cloud |
| `src/comparing.rs`, `src/likeness.rs`, `src/twins.rs` | duplicates: what is noted of each file in the background, when two pictures look the same, and the groups on the page |
| `src/correcting.rs`, `surface/correct/` | turn, crop, light and colour: the browser makes the new picture, the server checks it and saves it as a new version |
| `src/roaming.rs`, `surface/map` | the map: the server puts pictures close to each other together for the part in sight, the browser draws the land |
| `src/consent.rs`, `src/looking.rs`, `src/grouping.rs`, `src/people.rs` | faces: who switched them on, which picture is next, the groups, and the pages. `src/eyes` holds the models and is the one place that runs them |
| `src/ruling.rs`, `src/nightly.rs` | what the administrator allows, and the job at night: it only fills the lists of the running part |
| `src/marks.rs` | favourites, archive and the details of one picture |
| `src/albums.rs`, `src/rights.rs`, `src/shelf.rs` | albums, who they are shared with, and their addresses |
| `src/open.rs` | which pictures of an album the reader may open: asked once per folder, because rights in Files only add up on the way down, then file by file for at most 60 |
| `page` | the page, drawn with the elements of `@a-cloud/ui` |
| `surface/timeline` | the grid, the bar of months and the large view; only what is in sight is in the document |
| `tests` | tests against a real PostgreSQL; `tests/pictures` are generated |

The folder a person uploads to and every "Save to a folder" go through `src/storing.rs`; previews made by a browser go through `src/previews.rs`.

A picture belongs to a row per person, so nobody shares anything with somebody else by accident.

## Working on it

```bash
npm install
```

```bash
acloud-plugin dev
```

```bash
cargo test && npx vitest run
```

## Pictures in the listing

From the NASA Image and Video Library, images.nasa.gov, not under copyright, without people in them. NASA does not endorse this app. The days shown are made up. Numbers there: `Artemis II at the pad sunset 01282026_1`, `Artemis II at the pad sunset 01282026_14`, `Artemis II at the pad sunset 01282026_2`, `Artemis II at the pad sunsetting 01292026_13`, `Artemis II at the pad sunsetting jet in background 01292026_11`, `Artemis II at the pad sunsetting jet in background 01292026_6`, `Artemis II at the pad sunsetting jet in background 01292026_9`, `PIA05983`, `STS052-23-022`, `art002e010399`, `art002e019570`, `as13-60-8588`, `iss023e058455`, `iss030e119777`, `iss047e000320`, `iss058e005282`, `iss062e148363`, `iss071e364425`, `s04-41-1206`, `s06-45-097`, `s33-82-071`, `s65-63926`, `sl4-137-3566`, `sl4-137-3700`, `sl4-141-4340`, `sl4-142-4542`, `sts056-152-033`, `sts056-90-0034`, `sts065-102-034`, `sts066-106-092`, `sts066-107-010`, `sts066-152-022`, `sts066-208-025`.

## Names of places

`src/atlas/places.bin` is made from GeoNames, geonames.org, CC BY 4.0: places of 15,000 people and more, with the names in English and German, shortened and packed by `places/build.py`. GeoNames changes every day and offers no fixed versions, so the made file (0.9 MB) lies in git. To make it again, put `cities15000.zip`, `countryInfo.txt`, `admin1CodesASCII.txt` and `alternateNamesV2.zip` from download.geonames.org/export/dump into a folder:

```bash
python3 -I places/build.py FOLDER src/atlas/places.bin
```

## The map

The land and the borders come from Natural Earth, naturalearthdata.com, public domain, through the npm package `world-atlas`. The coarse map is part of the page. The fine one (3.7 MB) is loaded from this server when somebody comes closer; it does not lie in git. Before a package is built:

```bash
sh places/coast.sh
```

It copies the file out of `node_modules` and checks its sum. Without it the map works, only coarser. Nothing is asked from outside, neither by the server nor by the browser.

## Data behind the faces

The weights lie outside git, in `data/`, and come in the package. `models/models.sh` fetches them from pinned sources, makes them smaller and checks the sums; run it before a package is built or the tests run. What people are told stands in [docs/faces.md](docs/faces.md), what the app cannot do in [docs/limits.md](docs/limits.md).

`src/eyes/child.txt` was learnt from FairFace by Kimmo Kärkkäinen and Jungseock Joo, CC BY 4.0.
