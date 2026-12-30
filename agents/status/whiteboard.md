# Whiteboard: status

## Ready for a first release

**`app/whiteboard` at commit `83039103`**, on the newest `main`; later commits there change only this file. The extra branch `app/whiteboard-ready` was not made: the order for this app allows pushing to `app/whiteboard` only. Proposal: the lead cuts it from that commit.

- **Needs** a.cloud 0.8.2 or newer (`min_acloud` in the package). It was tried with 0.8.3 only. The package is 0.95 MB, 0.34 MB of it the pictures for the store.
- **In it:** drawing, working together, comments, templates, voting, timer, sorting, search on the board, presenting, links, saving as picture, SVG and PDF, printing, keys and outline.
- **Not in it:** what stands with "no" in the table below, and `plugins/whiteboard/docs/limits.md`. Nothing of it is visible in the app.
- **Stands in** the README, `release-please-config.json`, `.release-please-manifest.json` and under `coming` in `build.sh`, as one commit of its own (`733812d3`). For a release it moves from `coming` to `apps`.
- **Not tested:** see "Not checked".

## The reading of 733812d3: four points, all cured

1. **A file that is gone.** `FILE_REMOVED` now only marks the file in the table `gone`. The mark goes when the file changes, is opened or is seen again. After 400 days a nightly job looks once more whether the file is there and only then deletes comments, votings, timer, pictures and pins. The trash of a.cloud has no time limit of its own (its source has no age rule, `trash.retention` is only planned), so there is no number to be longer than; 400 days is my proposal. A job sees only files inside given folders: a board given on its own, marked, and opened by nobody for 400 days loses its comments although it may still exist.
2. **Pictures.** The board is not saved while a picture on it is missing; the bar says "Not saved", a sentence says why, and it is tried again. Each save tells the server which pictures are in the file, and only those copies are released, three days later. A picture that no save held for 30 days goes too. A board whose file already came without a picture can still be saved.
3. **Undo** of adding, and redo of deleting, leave a thing alone that somebody else changed since, also when I went on writing in it after them.
4. **A closed room** is read-only at once. What was not sent goes with the board when it is opened again, or into a copy. After an update of the app only the copy is offered, because the new page begins with an empty memory. The same holds for somebody whose right to change is taken back while they were offline. Before opening again the page asks whether the board is still there.

Found and cured on the way: a refused change was shown as a lost connection until the next change; opening a board again whose share was taken back led to the "not found" page and lost the unsent work.

**The eleven smaller points did not arrive in this session.** Please put them into `agents/whiteboard.md` on `lead/briefs`.

**Fields of people:** none are needed.

**Open, with a proposal:** when a given folder itself is withdrawn, only `FOLDER_WITHDRAWN` comes and names no files, so what belongs to its boards is kept without end. Nothing is lost. Proposal: later remember the folder of a board, and mark its boards then.

Branch `app/whiteboard`, folder `plugins/whiteboard`. Working name "Whiteboard", kept in `listing.toml` only.

## What people do most, in order

1. Open a board, move around and zoom.
2. Write notes, many and fast.
3. Move, colour and arrange what is there.
4. Draw shapes and arrows between them.
5. Do it together: see who is where, follow, talk about a place.
6. Run a meeting on it: template, timer, voting, sorting the notes.
7. Take the result along: picture, PDF, a frame in a talk.

## Functions

Sources: public help pages of Miro, FigJam and Microsoft Whiteboard and the public source of Excalidraw, read on 30 December 2026. Miro's help centre refuses direct reading, so its facts come from search summaries of the pages.

| Function of the model products | Here | If not |
| --- | --- | --- |
| Endless surface, zoom, zoom to all, hand | yes | |
| Notes with letters that fit, next one with Tab | yes | |
| Text, shapes, arrows that stay attached, pen, marker, eraser | yes | |
| Pictures from Files, dropped, pasted | yes | |
| Frames | yes | |
| Choose, group, align, spread, lay out, order, lock, copy | yes | |
| Undo per person | yes | |
| Pen draws while a finger moves | yes | |
| Pointers with names, who is here, follow | yes | |
| Bring everybody to me | no | next |
| See only | yes | |
| Comments at a place, answers, mentions, done | yes | |
| Reactions on comments, and a sign that flies over the board for everybody | yes | |
| Reactions that stay on a note | no | next, with the voting |
| Templates: looking back, plan, tasks, week, mind map, flow | yes | |
| Voting with votes hidden until the end, timer for everybody | yes | |
| Sort notes by colour or person, list to notes | yes | sorted notes may stand over the edge of a small frame; growing the frame comes next |
| Present frame by frame, search on the board | yes | |
| Links on things | yes, https and mail | |
| Picture, SVG, PDF, print, `.excalidraw` | yes | |
| Found in the search of the cloud | partly, by the file name | needs core 1 |
| Board beside a call, card in Wiki and Projects | no | later, needs core 4 |
| Outline as a list, all but free drawing with keys | yes | |
| Tables on the board, live documents, cards of other apps | no | later, needs the general way of the platform |
| Sorting by meaning, making pictures (AI) | no | left out, needs a model the platform decides on |
| Import from other whiteboards than Excalidraw | no | later, their files are not open |
| Video, audio, web pages on the board | no | left out: a surface has no network |

## Design

**A board is a `.excalidraw` file.** Nothing else holds its content. Rights, versions, copies and places are those of the file.

**While it is open** the platform's room of the file (`live.join('file', id)`) carries small steps: a new thing, some values of a thing, things gone. The room gives them one order. Everybody applies them in that order, one's own unanswered steps on top. Two people who change different values of one thing both keep their change; for the same value the later one counts.

**No loss, no double.** Every bundle has a name of its own, `window.number`, and is sent again under it until it is answered. What the room keeps as its short state says up to which number each window is in it, so after a long break a bundle is known as taken or not. A refused bundle is cut into single steps; a step that is still refused is taken out, told to the person, and those behind it go on.

**Saving.** One open window, the first that may write, writes the file a moment after the last change, and notes the version in the room. If it leaves, the next one does it. A file changed elsewhere becomes the new ground, and steps that were not saved are put on it again.

**Limits from the start.** A bundle ends at 60 KB or 90 steps. A thing is at most 45 KB. Pictures never go through the room: they are uploaded, and stand at the front of the file so that only its end is written again.

| Table | Holds | A person is gone |
| --- | --- | --- |
| `opened`, `place` | what I opened, where I save (shared with Office and PDF) | goes |
| `picture` | an uploaded picture of a board until it is in the file | the author's name goes, the picture stays until it is in the file |
| `gone` | since when a file is gone | names nobody |
| `remark` | comments of a board and where they stand | stay, with "Somebody who left" |
| `reaction` | signs on comments | goes |
| `ballot`, `vote` | a voting and who voted for what | stay without the person |
| `clock` | the timer of a board | stays without the person |

**Rights.** Every request asks Files for the file first. Who cannot open it gets "not found". Who may only read sees everything, may comment and vote, and changes nothing. Counts of a voting that runs are sent to nobody.

**Screens.** The start page with templates and the boards opened last; the board with the bar of an open file, tools at the left (below on a phone), what can be done with the chosen things right above them, people and zoom in the corners, comments in a side panel.

## The riskiest part: own engine or Excalidraw

Measured on 30 December 2026 in headless Chromium without a graphics card, 4 cores, 1440x900. Pictures a second are the frames of `requestAnimationFrame` during two seconds of wheel events, 5,000 things on the board.

| | Excalidraw 0.18.1 (MIT) | small engine of our own |
| --- | --- | --- |
| Size sent first, packed | 530 KB, and 14 MB of fonts in the package | 12 KB for the engine alone |
| Moving at 10 % zoom | 49.7 a second, slowest 83 ms | 60 a second |
| Zooming | 59.3 a second | 60 a second |

tldraw was not measured: its licence does not fit. **Decided: a small engine of our own.** It is smaller and quicker, its bars are those of the kit, and the steps between people are ours to split. No code was taken from Excalidraw; only its file format is read and written. What it costs: what Excalidraw draws by hand (rough lines) is drawn plain here, and stays in the file untouched.

**In the running app, 5,000 things**

| | one pixel per point | two pixels per point |
| --- | --- | --- |
| Opening until the board stands | 0.66 s | 0.77 s |
| Moving | 60 a second | 60 a second |
| Zooming | 58.5 to 60 | 47.5 to 60, slowest 50 ms |
| Drawing with the pen | 60 | 60 |

**Between two people** on one machine, from the click to the pixel on the other screen: a new note 89 ms (middle of 20, slowest 5 % 96 ms), a line while it is drawn 95 ms.

**Twenty people at once:** 3 browsers and 17 small clients that send what the app sends, 8 seconds. All 296 things were there, the same in every browser and once each, nothing refused, everybody even 70 ms after the last change. A browser drew 59.8 pictures a second meanwhile. Twenty whole browsers on this one machine overload it: the server closed the lines once, they came back, and nothing was lost.

**Steps 1 and 2, the test of the order:** 1,000 things, three browsers, one without a line for ten seconds while all three work, on 1440 and 390 px: 1,076 things afterwards on every screen and in the file, none missing, none twice. Run again at the end, both widths at the same time: the same numbers. This run found that the window that saves waited up to 15 seconds after its connection came back; it now saves 2 to 4 seconds after all are the same, and a test holds it.

**Two people change the same thing:** different values both stay; for the same value the later one counts on every screen.

**A long time without a line:** one of two people had no connection for eleven minutes and wrote before, during and after it, while the other made 82 notes. Afterwards both had all 85, none twice, 16 seconds after the line came back. A whole hour was not waited for; what happens then is the same way (the file and the short state of the room are read, and the own unanswered steps are put on top), and is covered by a test with a room that has forgotten its old steps.

**Saving a board as a file, 5,000 things and 20 pictures:** picture 0.4 s, SVG 0.3 s, PDF 1.0 s, from the click to the question where to put it. Every one of the 4,980 words is found in the PDF.

## Checked

- `./build.sh test whiteboard` on the commit above: 35 tests of the server part (31 of them against PostgreSQL), 126 of page and surface, clippy, types and `acloud-plugin check`, all without a fault.
- In the running app, English and German, light and dark, 1440 and 390 px: start page, board, comments, voting, result, looked at in all eight combinations (pictures below); the closed board too.
- In the running app: a share taken back, made read-only and given again while somebody wrote offline; the app updated meanwhile; a board with a comment put into the trash and restored.
- By hand with a mouse: following somebody, a link set, refused (`javascript:`) and opened, everything copied to another board and undone, a list to notes, sorting by colour and person, every way out with frames and without.
- With keys only: placing, writing, joining, moving, resizing, commenting.
- Hostile files and SVG texts: tests in `surface/tests/file.test.ts` and `out.test.ts`.

Found and cured on the way: PDF and print failed on a board without frames; links could be set but not opened; on a phone the vote buttons covered small notes (now the note itself is pressed).

## Not checked

- A missing picture in the running app; only by tests of the page and the server.
- The 400, 30 and 3 days were not waited for; the tests move the dates in the database.
- Real phones, tablets and pens; the keyboard of iOS; Firefox and Safari. All was measured in Chromium with emulated touch.
- A computer with a graphics card, and a slow phone.
- The print window of the browser itself. The pages it gets were made into a PDF and looked at.
- A real screen reader. Names, roles and order were checked in the tree of the page.
- A whole hour without a connection (eleven minutes were).
- Files of newer Excalidraw versions than 0.18, beyond the kinds in the tests.

## Pictures

In `plugins/whiteboard/pictures/`, each as `<what>-<1440 or 390>-<light or dark>-<en or de>.png`, with made-up content: `start`, `board`, `talk` (comments), `voting`, `result`, `closed` (a board that was closed with unsent work).

![Board](../../plugins/whiteboard/pictures/board-1440-light-en.png)
![Voting, German, dark](../../plugins/whiteboard/pictures/voting-1440-dark-de.png)
![Phone, voting](../../plugins/whiteboard/pictures/voting-390-light-de.png)

## Next

1. Bring everybody to me, and reactions that stay on a note.
2. A frame that grows when sorted notes need more room.
3. Cropped and mirrored pictures of Excalidraw shown as they are there.

## Needs from the core

1. **Search entries about a file.** `search::Entry.about` takes only kinds of the app. A board is a file, so its words need an entry that whoever may open the file finds, leading to the place on the board. Smallest form: `about: Subject::from(&entry)` as notifications already take it.

2. **Kinds of files an app opens.** Files knows `.excalidraw` only as `application/octet-stream`, and a picker takes only media types, so choosing a board in Files offers every file of an unknown kind; a wrong one is refused with a sentence. Smallest form: what an app names under `[[opens]]` can be asked for in the picker, and Files shows the app's sign for it.
3. **Many people in one room.** Each change of who is there makes the server read the list once for every person in the room, and when the server cannot prove all rights within four seconds it closes every line at once; the pages come back after 2 to 20 seconds. Seen with 20 whole browsers on one machine. The app now changes its presence rarely; the way back could be quicker.
4. **Place in other apps.** When the platform has its general way, a board would offer: a card with its name, a small picture of it and who is on it now, opening the board (or one frame of it) by a click; and the open board beside a call in Chat, everybody with the rights they have on the file.

## Needs from the kit

1. **FilePicker** cannot begin in a given folder, so saving a picture always begins at the top and not beside the board. Smallest form: `at` with the id of a folder.
