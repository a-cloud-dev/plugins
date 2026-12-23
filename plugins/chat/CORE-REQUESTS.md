# What the chat needs from the platform

Each entry says what is missing, what a user notices today, and the interface the plugin would use. What costs users most comes first. Nothing here is worked around in the plugin.

## 1. The side bar as a narrow strip

**Asked for by the owner on 2026-12-23**, after seeing the three columns: two side bars beside each other are one too many.
**Missing:** the side bar of the cloud is 224 px wide with words. A plugin can neither narrow it nor hide it (`Shell.tsx`: only the reader folds it away with the menu button). Beside the list of chats it reads as a second navigation.
**A user notices:** 544 px of 1440 are navigation, before the first message.
**Interface:** `<Page nav="strip">`: at 1024 px and wider the side bar is about 64 px wide, each `NavItem` shows its icon with a small word below, a count or a dot at the icon, and the button for new things is a plus. The list of the plugin stands directly beside it. Below 1024 px nothing changes. The plugin needs one word for it, nothing else.

## 2. Times of messages are wrong on the real server

**Fault:** the server hands `origin_server_ts` out as it is, in milliseconds (`crates/core/src/capabilities/chat/fold.rs`, `at: row.origin_server_ts.unsigned_abs()`). The SDK reads the number as seconds (`crates/acloud/src/host/wasm/chat.rs`, `fn time(seconds: u64)`). The value is cut to the last possible moment.
**A user notices:** every message carries "31 December 9999, 23:59". Days are not told apart, and rooms cannot be sorted by time. The same holds for `Receipt::at`. The stand-in of the tests gives seconds, so no test sees it. For the pictures and the walk in the browser the unit was corrected in a private copy of the SDK; the plugin itself is built with the official one.
**Interface:** one unit on both sides, written into `chat.wit`. The plugin needs no change.

## 3. The focus never reaches a surface

**Missing:** the frame of a `Surface` may not take the focus before the first click into it (`focus-without-user-activation is not allowed in this document`), and the page cannot give it. This is also so after a click on a channel in the side bar.
**A user notices:** one opens a chat and wants to type. Here one click into the field comes first, every time.
**Interface:** `canvas.focus()` from `useSurface`, and `<Surface autoFocus>`.

## 4. The height of a surface

The height is fixed: `100dvh - 12rem`, or a number of pixels. The owner did not accept the empty strip this left below a chat, so the plugin measures: it asks for a tall frame once, sees how much of it is visible, and asks for that number. This follows a window that gets smaller or changes its width. A window that only gets taller is not noticed until the page is loaded again.
**Interface:** `<Surface height="fill">`, as high as the page leaves room. The measuring (`useHeight` in `surface/talk.tsx`) is deleted then.

The title line of the page is left out in Chat, Teams and Activity by an empty `title`, because a second head stood above the one of the conversation. If that is not meant to work, please offer `<Page header={false}>`.

## 5. Links and downloads out of a surface

The frame may neither open an address nor save a file. A link in a message and a file take a dialog of the page and a second click.
**Interface:** `surface.open(address)`, opened by the page in a new tab, and `surface.download(name)` for a file the page handed over.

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

## 11. Counts in the side bar

`NavItem` has a label, an icon and a colour, but no count and no strong text. The plugin writes the count into the label: `fleet (2)`.
**Interface:** `NavItem count strong`.

## 12. Files of a message without a copy

A page cannot show a file of a room. The plugin copies it into its own storage for a day.
**Interface:** `page.chat_media(name, uri)`.

## 13. The stand-in differs from the server

Room kinds (`direct`, `room` instead of `dm`, `group`), the key of mentions in the content, and whether a thread holds its first message.

## 14. Smaller things

- Shortcuts with `mod` and a letter, and `escape`, while typing.
- Do not disturb for all plugins at once.
- **A fault, every plugin with a surface:** `theme.dark` is `false` when a page is loaded in dark mode, until the person changes the mode. `resources/views/app.html` sets only `data-theme`, while `surfaceTheme()` asks for the class `dark`. A user notices light scroll bars and fields in a dark app, and wrong colours under `.dark`. Either `dataset.theme === 'dark'` there or the class in the page.
- A `Surface` shows nothing until its frame has loaded, a white area on a slow line. A quiet sign of loading after half a second, drawn by the core.
- For screen readers: a page with `<Page title="">` has no heading of the first level, and the frame `/plugin-realm` has no `lang`.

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

The kit also has no icons for video and phone and no size for `Avatar`. This is why the calls are drawn in the surface.

## 21. The window that stays

**For `keep` on `DockWindow`, exactly:** one window per person with a running call: picture of the one who speaks, name, time, and buttons for microphone, camera, back to the call and hang up. It appears when the person leaves `/call/{room}` while still in, and goes with hanging up.
The sound must not break off between the page and the window: the connection has to live in the kept part from the start, and the page only shows it larger. About 320 by 200 px, on a phone a line at the top.
A second use: one conversation kept open beside another app, 360 by 480 px, with its own surface. Losing the line or signing out closes both.
