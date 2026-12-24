# What the chat needs from the platform

Each entry says what is missing, what a user notices today, and the interface the plugin would use. What costs users most comes first. Nothing here is worked around in the plugin.

**Delivered and taken up:** with SDK d71ddcb 1 the narrow side bar, 2 the times, 3 the focus, 4 the height, 5 links and downloads, 11 the counts, and `theme.dark` of 14; with SDK caa4e90 20 the card above the page, 21 the window that stays, 22 the bar from 720 px, heads that fit, and `useNarrow`. 18 the list column is there; it stands beside search, saved and new messages. Beside a conversation our list stays in the surface, because it folds groups, has a menu per line and changes with what is typed without asking the server. The numbers of the others stay.

## 23. The card is covered on a page with a calendar

`Notice` stands in a layer with `z-2` (`ui/hooks/noticeHost.ts`), but the page below has no layer of its own, so whatever sticks in it lies above: `AppHeader` with `z-10`, the head of `Calendar` with `z-6`, of `Table` with `z-10`, of `Timeline` with `z-30`.
**A user notices:** a call that rings while the calendar is open shows half a card, and "Accept" cannot be pressed. On the other pages it works.
**Seen with:** SDK caa4e90, a.cloud 5aec211c, `/apps/chat/meetings` at 1440 by 900; `elementFromPoint` on "Accept" gives the head of the day.
**Fix:** `isolate` on the page, or the layer of the notices above all that sticks.

## 24. Files over 20 MB in a message

An upload may have 256 MiB now, a file in a message still only 20 (`MOST_FILE` in `capabilities/chat/send.rs`): 60 MB are uploaded and then refused with "too much at once". Teams takes far larger ones. We stay at 20 MB and say so before the upload.
**Interface:** the same limit for both.

## 25. Two quick presses on different chats open the first

The fault of 24 December, 02:45, hits going to a page too. Measured in the browser: two chats pressed 0 or 40 ms apart, 4 of 6 times the first one stays open and the second press is lost (`busy` in `remote/host/session.ts`). From 120 ms on all was right here; on a slow line the time grows with the answer. Changes are not lost with us, they go through `useCall`, which has no such lock.
**Interface:** for a `get` the last press wins at once, and the answer of the one before is thrown away. In a line behind each other, somebody who runs down the list would wait for every chat in between.

## 26. The search field of the bar

It took over our three fields well. Two things are missing:

- What was typed stays after an entry was chosen with Enter: "cle", Cleo's chat opens, the field still says "cle", and the next search begins with "cletours". `value` cannot empty it, for it was empty all the time. **Interface:** choosing an entry of `commands` empties what was typed.
- A page cannot lead into the field. "Search in this chat" (Ctrl F, as in the original) opens our search with the filter set, and the person has to press the field. **Interface:** a flag in `search`, or an effect, that puts the cursor there.

## 27. The title of a page cannot scroll away

The rule of 2026-12-24, 09:00 wants the title as the heading of the content, without a line and never stuck below the bar. `AppHeader` is `sticky` with a line, and a page without it gets the same head from `Page`, above the part that scrolls. So it stands on our pages Later, Channels, People, Team and Call. Mail has found the same.

Wished: `Page` draws its title and the buttons beside it in the part that scrolls, without a line. The lead does it with kit 0.84; we leave our `AppHeader` until then. The calendar is different: its head holds the steps from week to week and the views, which must stay in reach, so it waits for the actions in the one bar.

## 28. A closed CommandPicker leaves the keyboard nowhere

`Dialog` and `SidePane` use `useReturnFocus`, `CommandPalette` does not. After Escape in "Remind me" or in the switcher the focus is on `body`, so the next arrow or letter goes nowhere (walked on 73fdd82f). Wished: the same hook there. Our surface already puts the keyboard back on the message once it gets the focus.

## 29. Meetings on the calendar app

Done on 2026-12-24 as `agents/calendar-leaves-the-core.md` says: `src/datebook.rs` calls `calendar::between`, `plan` and `cancel`, the calendar is an optional app, `acloud::collections` is gone from chat. The functions we call stand in `deps/calendar.wit`. **For Calendar: please offer exactly these**, or tell us, then one `acloud-plugin add --optional calendar` and `datebook.rs` follow.

- `between(from, to)`: times in UTC as text (`2027-03-01T08:00:00Z`). Each `date` has `uid`, `key`, `title`, `place`, `guests` (with the one who planned, each `person` and `name`), `start`, `end`, `all_day`.
- **`key` is the key of the app that asks**, also when a guest asks and not only the person who planned. Chat finds the chat, "Join" and the code by it. Entries of others have none.
- `plan(planned)`: `key`, `title`, `text`, `place`, `zone`, `start` and `end` in local time (`20270301T090000`), `repeat` (`never`, `daily`, `workdays`, `weekly`, `monthly`), `guests` as ids of people.
- `cancel(key)`: whether there was one.
- An event of a plugin carries only the id of a row, not the person. For "the dates of a person have changed" chat needs to know whose; until it is said how, the week is drawn anew only when it is opened or when chat itself plans.

Tried on 73fdd82f with a small calendar of our own beside chat: planned, seen by the guest with "Join", cancelled.

## 30. A call to an optional app that is missing answers 403 for the whole page

The guide says: "The call then answers that the plugin is not there, and you can go on." On 73fdd82f the server ends the whole request instead: `route` in `crates/runtime/src/hop.rs` asks the authorizer first, that denies without an edge, and `Error::Denied` traps the guest. So "Calendar" in chat is "No access" (403) as long as no calendar offers the functions; everything else in chat works. A plugin cannot catch that. In the tests of the SDK the same call answers `Unavailable`, and our page for it is there.

Wished: an unbound optional import answers `failure.unavailable` to the caller.

Also seen: the calendar installed **after** chat was not bound until chat was installed again. Wished: a new app binds the optional imports that wait for it.

## 31. Names that an `export` module cannot use

A `struct Guest` in `#[acloud::export]` clashes with the generated trait `Guest` (E0574, E0782, pointing at the attribute), and a type `Plan` beside a function `plan` clashes in the description. Calendar would step on both. Wished: other generated names, or an error that says which name is taken.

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
