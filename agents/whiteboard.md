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

The eleven smaller points were sent to the session; if they did not arrive, say so in the status.
