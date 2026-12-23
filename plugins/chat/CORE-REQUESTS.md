# What the chat needs from the platform

Each entry says what is missing, what a user notices today, and the interface the plugin would use. What costs users most comes first. Nothing here is worked around in the plugin.

**Delivered with SDK d71ddcb and taken up:** 1 the narrow side bar, 2 the times, 3 the focus, 4 the height, 5 links and downloads, 11 the counts, and `theme.dark` of 14. The numbers of the others stay.

## 6. Rooms in the search of the cloud

`mod+K` belongs to the cloud, also while a surface has the focus. In a chat people expect it to jump to a conversation. Entries of `acloud::search` hang on grants of the plugin; copying the members of rooms into grants would show rooms to people who were removed elsewhere, so this was not done. The plugin uses `Ctrl/⌘ J` in a room and `K` elsewhere.
**Interface:** rooms as entries of the provider of the chat, or `<Page find={options}>` that adds entries of the plugin to `mod+K`.

## 7. Sending as the person at a later time

**Missing:** only a request of a person reaches rooms. A job gets no access.
**A user notices:** "Schedule message" does not exist.
**Interface:** `chat::send_at(room, message, at)`, kept by the server, with a list and a way to take it back.
The undo of a deletion needs the same: today the browser waits, and a closed tab loses the deletion. A deletion booked as the person with a delay of seconds, which can be called back, closes this.

## 8. Channels that anyone may join

**Missing:** rooms are private. The plugin offers a listed channel and a request to join that a member grants.
**A user notices:** joining a channel needs somebody else instead of one click.
**Interface:** `NewRoom { listed: true }`, `chat::listed()`, `chat::join`.

## 9. Lists the server knows already

Mentions of the person across rooms, files of a room, pinned events, and `Notify` in the room list. The plugin reads the newest messages of the newest rooms instead, so old mentions are missing.
**Interface:** `chat::mentions(after)`, `chat::files(room, after)`, `Room::notify`.

## 10. The other person of a direct message

`Room` has a name but not who the other person is. Their status is shown only after the room was opened.
**Interface:** `Room::person: Option<String>`.

## 12. Files of a message without a copy

A page cannot show a file of a room. The plugin copies it into its own storage for a day.
**Interface:** `page.chat_media(name, uri)`.

## 13. The stand-in differs from the server

Room kinds (`direct`, `room` instead of `dm`, `group`), the key of mentions in the content, and whether a thread holds its first message. New with d71ddcb: a file of a message may be kept on the server but not in the stand-in (`the content of a file or message is not yours to keep`), so no test sees a file of a room arrive on a page.

## 14. Smaller things

- Shortcuts with `mod` and a letter, and `escape`, while typing.
- Do not disturb for all plugins at once.
- A `Surface` shows nothing until its frame has loaded, a white area on a slow line. A quiet sign of loading after half a second, drawn by the core.
- In `Calendar` the spoken name of a day and of an entry does not hold the words one sees (axe, `label-content-name-mismatch`): the time is spoken in another form than it is written.
- A `NavItem` with a `count` in the strip is spoken as "Chat, 1" but written the other way round (axe, `label-content-name-mismatch`).
- For screen readers: a page with `fill` has no heading of the first level, although it has a `title`, and the frame `/plugin-realm` has no `lang`.

## 15. What the service for calls needs for meetings

Most costly first. **Daily:** raise a hand; blur the background; see and choose camera, microphone and speaker before joining; share a screen; a list of who is in with mute for all. **Weekly:** a waiting room with letting in; recording into the files; live captions; reactions during a call. **Rarely:** breakout rooms; dialling in by phone.
Calls with picture and sound come as a service outside the core, and our own surface draws them. Until then `/call/{room}` shows who is in, rings, counts missed calls and keeps the history, without picture and sound. `acloud::calls` tickets are not used.

**For a part that keeps running (`#[acloud::service]`), exactly:** it passes sound and pictures between the people of one call, up to 50, mostly over UDP on one port for all calls, with TCP or TLS on 443 as the way out of strict networks; it needs the address under which browsers reach it.
Who may enter is decided by a `#[step]` with the database: room, person, a pass that lives a minute. The other way it tells who came, left or lost the line, so that "in a call" and missed calls stay right, also when it stops in the middle.
It holds nothing on disk except a recording that somebody started, which goes to the files as that person. A restart may end the calls that run; the browsers dial again by themselves.

**For a page:** camera, microphone and screen inside a surface, a list of the devices, and sound that plays without a click before, for ringing. Today a call rings aloud only after the person has clicked into the chat once.

## 16. Presence

The platform does not know who is there. A person sets available, busy, do not disturb, be right back, away or offline by hand; only "in a call" is set by the plugin.
**Interface:** `people::presence(ids)` with online, idle and last seen, an event on change, and a hand-set state that all plugins share.

## 17. The address of the server

A plugin does not know the address people open. An entry in the calendar can therefore only carry `Chat: abc-defg-hjk`, not a link that opens the meeting.
**Interface:** `host::address()`.

## 18. A list column in the kit

The list between the side bar and the content is drawn in the surface, because the kit has no such element: picture with a dot, two lines, time, strong text, groups that fold, a menu per line. Mail needs the same.
**Interface:** `<ListColumn label filters>` with `<ListEntry picture dot title line time strong to>`, resizable, one column at a time on a phone.

## 19. Things

Kinds of things this app has, what a card of each shows, and what it opens. A card of a thing the reader may not see says "No access", the same as for a thing that does not exist, never its kind, name or owner.

| Kind | Card shows | Opens |
| --- | --- | --- |
| `chat.conversation` | name, pictures of up to three people, last activity | `/c/{room}` |
| `chat.channel` | team sign, name, topic, number of people | `/c/{room}` |
| `chat.team` | sign, name, about, number of people | `/teams/{id}` |
| `chat.message` | writer, time, first two lines, where it stands | `/c/{room}?at={event}` |
| `chat.meeting` | title, day and time, people, whether it runs now | `/call/{room}` |

**Buttons we want on things of others:** on a file "Send in a chat"; on a mail, a task, an event and a document "Talk about it", which opens a conversation with the people of the thing and its card as first message; on an event "Join"; on a person "Write", "Call", "Video call".

**Slots our pages offer:**

| Name | About | Where | Size |
| --- | --- | --- | --- |
| `chat.message.card` | a thing linked in a message | in the bubble below the text | 480 px wide, up to 160 px high |
| `chat.message.actions` | one message | menu of the message | one line each |
| `chat.compose.insert` | the conversation being written in | beside the paper clip | one entry each, may open a dialog |
| `chat.tab` | a chat or channel | tabs of the head | the whole content |
| `chat.details` | a chat, a channel or a person | side panel "Details" | 320 px wide, up to 240 px high |
| `chat.meeting.side` | a running meeting | beside the picture | 320 px wide, full height |

## 20. A card above the page

Something that comes from outside and asks for an answer, such as a call, a reminder or a question of another person, needs a place above the page. `Callout` pushes the content down, `Toast` holds only text and no buttons, `Popover` opens only from its own button. In our surfaces we draw the card ourselves, on pages of the kit we cannot.
**Interface:** `<Notice avatar title text actions onAction>`, at the top right, above everything, announced to screen readers, moving nothing. Calendar and tasks need the same for reminders.

The kit has an icon for the phone now, but none for video.

## 21. The window that stays

**For `keep` on `DockWindow`, exactly:** one window per person with a running call: picture of the one who speaks, name, time, and buttons for microphone, camera, back to the call and hang up. It appears when the person leaves `/call/{room}` while still in, and goes with hanging up.
The sound must not break off between the page and the window: the connection has to live in the kept part from the start, and the page only shows it larger. About 320 by 200 px, on a phone a line at the top.
A second use: one conversation kept open beside another app, 360 by 480 px, with its own surface. Losing the line or signing out closes both.

## 22. Between phone and desk, and heads that fit

**From 720 to 1023 px** a page with `nav="strip"` shows its areas neither at the side nor at the bottom, only behind the menu button. A tablet held upright loses the five areas.
**Interface:** the strip from 720 px on; it takes 68 px.

**The head of a page on a phone** has one line that is cut off at the edge. Our calendar has a view, "Meet now", a menu and three buttons to walk, which do not fit on 375 px and are in the menu there.
**Interface:** `hideOnNarrow` on `Button`, `IconButton` and `Select` in `AppHeader`, as columns of a `Table` have it, or a head that puts what does not fit into a menu. And icons `back` and `forward`, so that walking takes 64 px instead of 220.

**A page does not know how wide it is.** Our calendar starts with one day on a phone; it reads the name of the browser for that, which says nothing about a narrow window.
**Interface:** `useNarrow()`, or `narrow="day"` on `Calendar`, and the arrows of its own also for a single day: now one walks the days on a phone through the menu.
