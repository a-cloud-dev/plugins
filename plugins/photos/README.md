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
| `src/marks.rs` | favourites, archive and the details of one picture |
| `src/albums.rs`, `src/rights.rs`, `src/shelf.rs` | albums, who they are shared with, and their addresses |
| `src/open.rs` | which pictures of an album the reader may open: asked once per folder, because rights in Files only add up on the way down, then file by file for at most 60 |
| `page` | the page, drawn with the elements of `@a-cloud/ui` |
| `surface/timeline` | the grid, the bar of months and the large view; only what is in sight is in the document |
| `tests` | tests against a real PostgreSQL; `tests/pictures` are generated |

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
