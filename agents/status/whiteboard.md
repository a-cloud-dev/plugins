# Whiteboard: status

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
| Templates | step 3 | |
| Voting with hidden votes, timer | step 3 | |
| Sort notes by colour or person, list to notes | step 3 | |
| Present frame by frame, search on the board | step 3 | |
| Picture, SVG, PDF, print, `.excalidraw` | step 4 | |
| Found in the search of the cloud | step 5 | |
| Outline and keys for everybody | step 6 | |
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
| `remark` | comments of a board and where they stand | stay, with "Somebody who left" |
| `reaction` | signs on comments | goes |
| `ballot`, `vote` | a voting and who voted for what | stay without the person |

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

**Steps 1 and 2, the test of the order:** 1,000 things, three browsers, one without a line for ten seconds while all three work, on 1440 and 390 px: 1,076 things afterwards on every screen and in the file, none missing, none twice.

**Two people change the same thing:** different values both stay; for the same value the later one counts on every screen.

**A long time without a line:** one of two people had no connection for eleven minutes and wrote before, during and after it, while the other made 82 notes. Afterwards both had all 85, none twice, 16 seconds after the line came back. A whole hour was not waited for; what happens then is the same way (the file and the short state of the room are read, and the own unanswered steps are put on top), and is covered by a test with a room that has forgotten its old steps.

## Needs from the core

1. **Search entries about a file.** `search::Entry.about` takes only kinds of the app. A board is a file, so its words need an entry that whoever may open the file finds, leading to the place on the board. Smallest form: `about: Subject::from(&entry)` as notifications already take it.

2. **Kinds of files an app opens.** Files knows `.excalidraw` only as `application/octet-stream`, and a picker takes only media types, so choosing a board in Files offers every file of an unknown kind; a wrong one is refused with a sentence. Smallest form: what an app names under `[[opens]]` can be asked for in the picker, and Files shows the app's sign for it.
3. **Many people in one room.** Each change of who is there makes the server read the list once for every person in the room, and when the server cannot prove all rights within four seconds it closes every line at once; the pages come back after 2 to 20 seconds. Seen with 20 whole browsers on one machine. The app now changes its presence rarely; the way back could be quicker.

## Needs from the kit

Nothing yet.
