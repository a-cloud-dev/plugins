# Whiteboard

One large board to think on together. Yardstick: Miro and Microsoft Whiteboard.

A board is a `.excalidraw` file in the Files of your a.cloud. Rights, versions, copies and places are those of the file. [docs/limits.md](docs/limits.md) names what does not work yet and how large a board may be.

## How it is built

| Folder | Content |
| --- | --- |
| `src` | the server part: opens and saves the file with `files::autosave`, never looks into a board |
| `src/remarks.rs`, `src/talk.rs`, `src/said.rs` | comments at a place, mentions, reactions |
| `src/ballots.rs`, `src/clocks.rs` | votings and the timer |
| `page` | the start page, the bar, comments and dialogs, drawn with the elements of `@a-cloud/ui` |
| `surface/model` | the things on a board, their shape, their order, taking back |
| `surface/draw` | drawing them |
| `surface/file` | reading and writing `.excalidraw`, pictures |
| `surface/live` | working together: one order of steps, no loss, one window that saves |
| `surface/tools` | what the pointer, the keys and the menus do |
| `surface/out` | picture, SVG, PDF, print |
| `surface/ui` | what stands around the board |

What comes from a file, from the clipboard or from somebody else goes through `surface/model/check.ts` before it is drawn. No code was taken from Excalidraw; only its file format is read and written.

## Working on it

```bash
npm install
```

```bash
acloud-plugin dev
```

The tests of the server part need a PostgreSQL 17, its address in `DATABASE_URL`:

```bash
acloud-plugin test
```

```bash
npm test
```
