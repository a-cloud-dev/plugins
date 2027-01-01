# Whiteboard: the order

Read `agents/new-app.md` first. Folder `plugins/whiteboard`, branch `app/whiteboard`, working name "Whiteboard" (in one place). Measured against **Miro** and Microsoft Whiteboard, for the feel also Excalidraw and FigJam. Examples to read: `plugins/office` and `plugins/pdf` (surfaces, files opened from Files, several people at once through the platform's shared steps, `[[opens]]`).

## First prove the riskiest part
Several people draw at once in a sandboxed surface: compare building on an open library (Excalidraw is MIT; tldraw's licence does not fit, check every one yourself) with a small engine of our own. Numbers: size of the surface, 60 pictures a second with 5,000 objects while moving and zooming (say how measured), delay between two people, what happens after an hour without a connection, two people changing the same object, 20 people at once. No outside addresses: fonts and pictures come along. Then decide and go on.

**A board is a file in Files.** It lies where the person wants it, is opened from there, shared by the rights of the file, copied, moved and versioned like any other; preferably in an open format that others read (such as `.excalidraw`). Say what speaks against it if you find something.

1. **Draw:** endless surface; notes, text, shapes, arrows that stay attached, pen, marker, eraser, pictures from Files, by dropping and pasting; frames; choose, group, align, lay out, lock, copy; colours of the suite; undo per person; keys as people know them; mouse, trackpad, touch and pen (also with a finger moving while the pen draws).
2. **Together:** pointers with names, who is here, follow somebody, see only, comments at a place with mentions, reactions.
3. **Work with it:** templates (retro, plan, mind map, flow, weekly plan, Kanban), voting with votes hidden until the end, timer, notes sorted by colour or person, turn a list of lines into notes, present frame by frame, search on the board.
4. **In and out:** picture, SVG and PDF into Files, import of `.excalidraw`; print. Every import is untrusted: an SVG is never inserted as it is.
5. **For the suite:** found by its words in the search of the cloud; a place for it beside a call in Chat and as a card in Wiki and Projects comes with the platform's general way: write under needs what it would offer.
6. **For everybody:** usable by keyboard as far as drawing allows, and an outline of the board as a list for screen readers.

Step 1 and 2 are done when three browsers work on one board of 1,000 objects at once, one loses its connection and comes back, and nothing is lost or doubled, on 1440 and 390 px.

## Two limits that others ran into

One batch of shared steps holds at most 64 KiB and one answer of the database 512 KiB. Split below them from the start and test with large content (a pasted picture, 5,000 objects), and never let one refused batch hold back later ones silently.

## 2026-12-30, noon: the design is accepted (7b558721)

- **Losing nothing** is the most important test: the window that saves is closed in the middle of saving, two windows both think it is their turn, the line is gone for ten minutes, the file is replaced in Files meanwhile. After each: every confirmed step is in the file, once.
- **A read-only person** may never be the one who saves, and their steps are refused by the server, not only hidden. Comments and votes of people who may only read are kept by the app, never written into the file.
- **Things from a file** (`.excalidraw` from anywhere, pasted things) are foreign data: links only http, https and mail, no foreign addresses for pictures, numbers within limits, sizes and counts capped, nothing drawn as HTML. A test with a hostile file.
- **Code taken from Excalidraw** (MIT) needs its licence text in the package and the place noted in the status file.
- **Quick with 5,000 things** on a board: say how it was measured. Zooming and drawing come before everything else.
- The search about a file is noted for the core.

- **2026-12-30:** the sign of the app is drawn, `agents/icons/whiteboard.svg`, rule in `agents/COMMON.md`.

## Reading of 733812d3 (30 December): four points before the first release

1. `src/lib.rs:297-303`, `src/model.rs:109-115`: `FILE_REMOVED` also comes for the trash, for moving out of a given folder and when access lapses. Mark as gone, delete only after longer than the trash keeps files, undo the mark when the file is back.
2. `surface/file/shelf.ts:36-37`, `surface/file/pictures.ts:102-104`, `src/model.rs:102-107`: never "saved" while a picture is missing; release a copy only once it is in the file.
3. `surface/model/undo.ts:97-98`: undo of "added" keeps a thing somebody else changed since.
4. `surface/live/room.ts:122-126`, `surface/tools/session.ts:137-151`, `page/screens/Editor.tsx:85-90`: read-only once the room is closed; unsent work is carried over or offered as a copy.

The smaller points stand in the next section.

## Reading of 18cd96db (30 December): close, six points before the first release

Points 1 to 3 are cured and well done. What is left can still lose work:
- **A. "Open again" pressed twice** (`page/work/again.ts:28`, `surface/whiteboard.tsx:46,60`): if the reopened board fails to load, its own "Open again" sends nothing along and overwrites the waiting work. Keep what waits if nothing new comes; offer the copy there too. Join waiting and new work instead of replacing it (`surface/live/room.ts:158-167`).
- **B. Text being typed when the board closes** (`surface/tools/session.ts:162-164`, `surface/tools/editor.ts:100`, `surface/ui/Writing.tsx:12,63-74`): the editor becomes read-only before the field hands over. Take the text first, then collect the unsent work.
- **C. Offline while the app is updated** (`surface/ui/Notices.tsx:39-42`): the platform refuses the old version with 409 and does not say so; the lead cures that in a.cloud. In the app: offer "Keep a copy" while the connection is cut.
- **D. A server fault drops a change** (`surface/live/sender.ts:53-57`, `surface/live/carrier.ts:86-91`): give up only on a real refusal; keep trying on 5xx and 429 with growing pauses.
- **E. Excalidraw boards lose content at the first save** (`surface/file/read.ts:133-138`, `surface/model/check.ts:22,30-37`): bmp and ico pictures, named and rgb colours, other links, text over 10,000 characters. Keep the original value beside the shown one, or warn before the first save.
- **F. Unreadable picture and undo** (`surface/file/shelf.ts:43-53`): delete a missing picture, save, undo: the board stays "not saved". It must save.

**Soon after, or named in `docs/limits.md`:**
1. Older comments vanish without a word (`src/remarks.rs:8-9,95-112`): load more, or say so.
2. A reader with a changed client can keep a new board on "Opening" or show invented things (`surface/live/members.ts:9-13,38-44`, `surface/tools/peers.ts:97-122`): ignore such signals from readers, a real writer begins after a time limit. A write flag per member is noted for the core.
3. Readers reload the file every 3 s when nobody with the right to write is there (`surface/live/room.ts:183-202`): show the file as it is, growing pauses.
4. A template can be laid twice (`surface/ui/Board.tsx:90-93`): decide after settling, drop it from the address.
5. An edit can bring back a deleted comment (`src/talk.rs:128-147,154-163`): a version column, or update single fields only if not deleted.
6. Results of ended votings change when somebody leaves (`src/ballots.rs:36,198-208`): store the counts at the end.
7. A thing with very many points cannot be scaled (`surface/model/change.ts:27-37`): thin the points in changes too, measure bytes.
8. Voting shows 400 of 2,000 things (`surface/ui/Votes.tsx:10,20`, `src/ballots.rs:9,13`): a limit of 400, rows limited per voting.
9. Copying more than 8 MB of pictures says nothing when copying.
10. More than 30 boards marked as gone hide the rest of the start page (`src/gone.rs:13,52`).
11. `docs/limits.md`: comments may go when nobody opens a board for 400 days after its mark.

One test per point that failed before. Then write the new commit into "Ready for a first release".

## Reading of ef531e04 (30 December): one new fault, then fit

A to F are cured, ten of the eleven smaller ones too (the write flag of a member has to come from a.cloud). One cure broke something:

**A second template replaces the first and what was written in it.** `surface/tools/clip.ts:78` gives the fixed names `laid0`, `laid1`, …; the menu Tools > Templates uses the same `lay` (`surface/ui/Board.tsx:100, 173`), and adding a name that exists replaces it (`surface/model/change.ts:17`). Fixed names only for the first template on an empty board (`useFirst`), fresh names from the menu. Tests: two templates one after the other, both whole; two people insert one from the menu at once, both whole.

With it, if quick: a reader sees the content from opening the board for up to 3 s after a change from outside (`surface/live/settler.ts:42`): load before showing. A copy of a very long text is cut without a word (`surface/tools/editor.ts:264`). The copy from "could not be shown" does not name missing pictures (`surface/tools/session.ts:156`). Then name the commit under "Ready for a first release"; only this difference is read again.

## Second version (2 January)

Your first version is in the store and all cures of the last reading are in `main`. First bring `app/whiteboard` up to date: merge `origin/main`, take the `main` side for `.github`, `release-please-config.json` and `sdk.commit`, drop nothing of your own folder. Stay on the SDK that `sdk.commit` names; what a.cloud 0.8.5 brings comes later with its own note. From now on a migration is only added, never edited: 0.1.0 is installed by people. Every new migration is tested on a database of 0.1.0 with rows in it.

In this order, each point with a test that failed before, pushed when done:
1. Your three: bring everybody to me, reactions that stay on a note, a frame that grows with sorted notes, cropped and mirrored pictures of Excalidraw.
2. A meeting on the board: timer, voting and "everybody writes hidden, then show" run together in one bar for the person who leads.
3. Export of a frame or of the whole board as PDF and PNG, one page per frame, in the order the frames are shown.
4. Connectors that go around things and keep their place when things move.
5. 2,000 things on a board and ten people at once: time per frame, messages per second, written down. Above 20 people the limit of the platform holds; say it to people before, not after.

When the points are done: news for people at the top of `listing.toml` (`version = "next"`, English and German, plain words), the whole `./build.sh test whiteboard` once on the last commit, and "Ready for the second version: <commit>" in the status with what was not checked. The lead reads it, and the owner decides about the store.
