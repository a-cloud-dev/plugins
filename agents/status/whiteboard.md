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
| Endless surface, zoom, zoom to all, hand | step 1 | |
| Notes with letters that fit, next one with Tab | step 1 | |
| Text, shapes, arrows that stay attached, pen, marker, eraser | step 1 | |
| Pictures from Files, dropped, pasted | step 1 | |
| Frames | step 1 | |
| Choose, group, align, spread, lay out, order, lock, copy | step 1 | |
| Undo per person | step 1 | |
| Pen draws while a finger moves | step 1 | |
| Pointers with names, who is here, follow, bring all to me | step 2 | |
| See only | step 2 | |
| Comments at a place, mentions, done | step 2 | |
| Reactions | step 2 | |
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
| `remark`, `mentioned` | comments of a board | stay, with "Somebody who left" |
| `ballot`, `vote` | a voting and who voted for what | stay without the person |

**Rights.** Every request asks Files for the file first. Who cannot open it gets "not found". Who may only read sees everything, may comment and vote, and changes nothing. Counts of a voting that runs are sent to nobody.

**Screens.** The start page with templates and the boards opened last; the board with the bar of an open file, tools at the left (below on a phone), what can be done with the chosen things right above them, people and zoom in the corners, comments in a side panel.

## Needs from the core

1. **Search entries about a file.** `search::Entry.about` takes only kinds of the app. A board is a file, so its words need an entry that whoever may open the file finds, leading to the place on the board. Smallest form: `about: Subject::from(&entry)` as notifications already take it.

## Needs from the kit

Nothing yet.
