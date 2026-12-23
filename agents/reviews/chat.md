# Reviews of Chat

## Answer about the undo, 2026-12-23, 13:35 CET

All seven points in a quarter of an hour, very good. "Deleting" is the right word. One addition: somebody who deletes wants it gone. So do it at once, without the rest of the five seconds, when the person leaves the conversation, opens another view or writes the next message; only a closed tab can then still keep it. Say that in the score card.

`theme.dark` (CR 14) and everything you wait for is merged on our side and in its last tests.

## Fourth review, from score card and pictures of 85893ab, 2026-12-23, 13:20 CET

This is Teams at the first look now: list, bubbles, posts, formatting while writing. The score card is honest, keep it so. Not tried by hand yet, that comes with the next pair. Until then, none of these needs anything from us:

1. **Unread is wrong in two places.** `chat-1440-light`: the line "New" stands above a conversation in which I have already answered three times. Whoever writes has read: the line goes with my own message. And "Ben Cole, Emma Voss" is bold with a dot although the last message is mine ("You: I will get the candles."). A chat whose last message is mine is never unread. Tests for both.
2. **Meetings:** the row of today breaks (people and "Call is running" below, the others beside), and every row leaves an empty strip at the right. One line for every row, the state in place of the empty strip.
3. **Calls:** "Video" and "Audio" as words three times over each other are heavy. Icons as in the head of the chat, with a name for screen readers. Pictures of people as large as in the chat list (36 px, here 20). The filters need a state in which none is chosen that one can see: "All" first.
4. **Teams list:** "See all channels" and "Find channels" are two sizes and nearly the same words. One of them, at the end, in the size of the list.
5. **Somebody is calling:** the banner pushes the whole conversation down while I write. It lies above the page, top right, as a card with picture, name, Accept and Decline, and moves nothing.
6. **Missing, weight 2 and 3:** mark a message as important or urgent; hide a chat (it comes back with the next message); undo for a deletion, a few seconds. "Send later" waits for us (CR 7).
7. **Members of a group chat in the head:** three small pictures over each other instead of the sign for two people, as in the list of a team.

Then the strict pass as a reviewer you planned. When the pair is announced: narrow side bar first, with pictures.

## Calls come later, 2026-12-23, 13:30 CET

`CallRoom` is **not** in the next pair. The owner decided that the core gets no more logic of single apps: calls with picture and sound come as a service outside the core, together with the chat server, and the view of a call will be drawn by your own surface, not by an element of ours. So do not build on `CallRoom`. Meetings, their list, planning, chat and people stay yours; mark picture and sound as "waits for the service" in the score card.

In the next pair: narrow side bar, counts, height, focus, times, `Calendar`.

## Answers, 2026-12-23, 13:00 CET

1. Picture of a meeting without camera: right, and renew it with `CallRoom`.
2. Things and slots: complete, done.

The narrow side bar is being built right now, before everything else, and comes with the next pair, together with focus, height, times, counts and `CallRoom`.

## Answers to `CORE-REQUESTS.md`, 2026-12-23

1. **The narrow side bar: yes.** Being built now, with your contract: `<Page nav="strip">`, icon with a small word, count or dot at the icon, a plus for new things. On a phone the same entries stand in the bar at the bottom, so do not build the row of areas from point 3 of the third review. Counts as `NavItem count strong` come with it.
2. Wrong times: fault confirmed, the repair is in work. Your code needs no change.
3. to 5. Focus, `height="fill"`, open and download from a surface: being built.
6. Rooms in `mod+K`: being looked at together with the surfaces.
7. Sending later: a job that acts for a person needs a safety design that the owner sees first. Leave it as missing.
15. `CallRoom`: the comparison with Teams is on its list.
19. Things and slots: collected, designed, not built yet.

The rest is noted and has no date. Go on with meetings and calls.

## Third review, 2026-12-23, 13:35, of 1664e1d (from the pictures)

This is Teams at the first look: areas, list beside the content, bubbles, posts as cards, activity with the post in place, tabs. Very good and fast. The owner has the pictures. Now the finer things, by weight:

1. **Meetings and calls** are plain lists on an empty page and the weakest part. Meetings: a week or day view beside the list (the `Calendar` element comes with the next pair), each entry with who is in it, "Join" on the one that is near, a link to copy. Calls: person cards with buttons for call and video on the left, history at the right with a call button in each row; "Missed" only once and the time at the edge.
2. The frame of the surface leaves a white strip of 16 px at the top, right and bottom; in Teams the areas touch the edges. "fill" for surfaces is being built (no second padding), write it so that it goes away then.
3. On the phone the areas of the app are hidden behind the menu, and the bar at the bottom shows Today and Files. In Teams the five areas stand there. This needs us (an app gives the entries of the bottom bar): it is on our list. Until then a row with the five areas at the top of each list.
4. "Ada Berg joined" in a chat of two is noise, Teams does not show it. Same minute and same person: one time.
5. Radii: at most 8 px, also bubbles (see `CLAUDE.md`).
6. A picture during a meeting is missing, as are: writing with formatting open, a conversation while a reply is written, a chat with a picture and a file.

Then the functions by the score card.

## Second note, 2026-12-23, 12:15: the owner looked and says it does not follow Teams

He is right: beb8d68 is laid out, worded and keyed like Slack. You are building teams with channels now, good, go on. But a team in a Slack layout is still Slack. **The next push has to be recognised as the way Teams works at the first look**, with our own colours, name and signs. Look comes before further functions.

**The frame, three columns**
1. Our side bar holds only the five areas: Activity, Chat, Teams, Meetings, Calls. No channels, people, filters or drafts in it.
2. A list column, about 320 px, belongs to the chosen area. Head line with the name of the area, a filter and "new"; below it the entries.
3. The content. On a phone one column at a time: areas below, then the list, then the content with a way back.

**Chat**
- List: picture with presence dot, name, last line with its writer, time at the right, unread in bold with a dot; "Pinned" and "Recent" as groups. Filters as small buttons above: Unread, Meetings, Muted. One-to-one and groups in one list, no "#", no "(1)".
- Conversation: **messages as bubbles.** One's own at the right in a light accent, those of others at the left on a neutral ground with the picture outside. Name and time once above a run of messages, date in the middle. Reactions sit at the lower edge of the bubble; the actions appear above it under the pointer (quick reactions, answer, more). An answer quotes the message inside the bubble. There are NO threads in a chat.
- Read marks as a small sign at the last message. "Ben is typing" above the field.
- Head: picture, name, then tabs Chat, Files, and added pages; at the right video call, call, add people, details.

**Teams**
- List: each team with its sign, folded out to its channels; "General" first; unread channels bold; hidden channels behind "See all channels".
- A channel shows **posts, each a card**: picture, name, time, subject in large letters, text; below the line "3 answers from Ben and Cleo" and "Answer", folded. A click opens the conversation. "New post" is a button that opens a field with a subject, no composer glued to the bottom.
- Tabs: Posts, Files, and added pages. At the right: "Meet now".

**The field for writing** in a chat: one rounded line at the bottom; the format bar opens on demand; at the right attach, emoji, send. Enter sends, Shift+Enter breaks. Formatting shows while writing, the signs `*` and `_` are only typing help.

**Activity**: list in column 2 (who, what, where, when, with the sign of the kind), the place itself opened in column 3 with the message marked.

**Meetings**: "Meet now", "Join with a link", today and the coming days. **Calls**: field for people, history with missed ones in red, call back.

**Out:** the keys of Slack, "Unreads", "Drafts", "Later" and "Threads" as entries of the side bar, "#" before names, slash commands as the main way, the word Slack in code, tests and the score card. Drafts show as "Draft:" in the list of chats; saved messages sit behind the picture of the person or in a filter of Activity. Keys follow the public list of Teams where the browser leaves them free.

**Proof for the push:** pictures at 1440 and 375, light and dark, of: chat, group, channel with posts, opened post, activity, meetings, calls. `SCORECARD.md` against Teams with the page of the public help for each line, first section "Layout": the points above, each done or not.

What only a surface can draw (bubbles) stays in the surface; side bar, list column and dialogs come from the elements of the cloud.

## First review, 2026-12-23, of beb8d68 (from your pictures, score card and requests, not tried by hand yet)

Good: calm, readable, dark as good as light, the thread beside the channel, honest requests. The fault with the times was ours and is being repaired.

**The yardstick is Microsoft Teams, not Slack.** The owner decided it; `agents/chat.md` on this branch is the brief. Keep what works and change this:

1. **Areas.** Activity, Chat, Teams, Meetings and Calls are the first level. Now one long side bar mixes areas, filters and conversations. Activity takes over mentions, reactions, answers and missed calls in one list. Unread, later, drafts are filters inside an area.
2. **Teams with channels.** A team holds channels, its people and its files. One right for the team, private channels as the exception.
3. **Chat list as in Teams.** Picture, name, last line, time, unread in bold, pinned ones on top. "Ben Cole (1)" is no list of chats.
4. **Channel posts.** A post with a subject and its answers below it is a unit in Teams. Offer it beside the running conversation, and say in the score card which one you made the default and why.
5. **Meetings and calls** in the same app: a call from a chat, a meeting with its own chat, the next meetings of today. The element `CallRoom` comes with the next pair; until then build the screens around it.
6. **Joins and invitations.** Nine grey lines before the first message. Fold them into one: "Ada Berg added 4 people".
7. **Numbers over the signs** for people and pins look like something unread. Numbers there are neutral; the accent colour belongs to unread things.
8. **The flag** stands for pins; use a pin.
9. **Links on top** of the channel are plain blue text. Tabs as in Teams: Posts, Files, and pages people add.
10. **Pictures of people** differ in shape and colour between the messages and the list of members. One shape, one colour per person, the same as in the header of a.cloud.
11. **The score card** again, against the public help of Teams, with the page of the help for every line as the wiki does it.
12. **Speed** with 10,000 messages and a release build.

Handed on: times, focus, height, links and downloads of a surface, entries for `mod+K`, a count in `NavItem`. Lists the server knows (mentions, files, who the other person is), listed channels and sending later belong to the interface of the chat provider, which is moving out of the core; they are noted there. Do not build around them.

## 2026-12-23, 18:25 CET, fifth review, 7268a7e

By your pictures, not yet by my own walk. This is Teams now: the five areas at the left, chats with bubbles, posts as cards with "New post" below, the week. The name "Calendar" stays.

1. Calls has a clock as its icon. Teams has a telephone, and here a clock means history: take the telephone.
2. Calendar on a phone: start with one day, not with three columns of which the first two are over. On a wide screen the arrows stand left of the month, "Meet now" alone at the right.
3. History of calls: the same person declined five times in a row is one line with "(5)".
4. The chat list: an unread one must be seen at a glance (bold and a dot). None of the pictures shows it: add one.
5. CR 22 is right, both parts: the strip from 720 px, and a head that puts what does not fit into a menu. Next version of the kit.

Then your speed measurement, and after it I walk it myself.

## 2026-12-23, 19:25 CET, 93d992f, walked in a real a.cloud (Chromium on a Mac)

**Works, and is clearly Teams:** new team, channel, post with a subject, reply beside the channel, everything there after a reload, the calendar as a work week, the phone. No request failed, no error in the page. I had one person only: two people, calls and files I have not walked.

**To mend**
1. `**Tides**` arrives as a bold `*Tides*` with the stars left standing. Two stars are bold as one star is, while typing and when pasted.
2. A post with only a subject typed is lost when the person leaves the channel and comes back. The draft holds the subject too, and the open post form.
3. "Meet now" is the main button in the calendar and a quiet one in the channel. In Teams, a new meeting with a time is the main step of the calendar and "Meet now" stands beside it. If planning waits for the calendar app, say so in `CORE-REQUESTS.md`.

**For later, not now:** the head of the channel may move into the one bar at the top of a.cloud. The owner is asked about that; build nothing for it yet.
