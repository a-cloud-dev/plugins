# What the chat needs from the platform

Each entry says what is missing, what a user notices today, and the interface the plugin would use. What costs users most comes first. Nothing here is worked around in the plugin.

## 1. Times of messages are wrong on the real server

**Fault:** the server hands `origin_server_ts` out as it is, in milliseconds (`crates/core/src/capabilities/chat/fold.rs`, `at: row.origin_server_ts.unsigned_abs()`). The SDK reads the number as seconds (`crates/acloud/src/host/wasm/chat.rs`, `fn time(seconds: u64)`). The value is cut to the last possible moment.
**A user notices:** every message carries "31 December 9999, 23:59". Days are not told apart, and rooms cannot be sorted by time. The same holds for `Receipt::at`. The stand-in of the tests gives seconds, so no test sees it. For the pictures and the walk in the browser the unit was corrected in a private copy of the SDK; the plugin itself is built with the official one.
**Interface:** one unit on both sides, written into `chat.wit`. The plugin needs no change.

## 2. The focus never reaches a surface

**Missing:** the frame of a `Surface` may not take the focus before the first click into it (`focus-without-user-activation is not allowed in this document`), and the page cannot give it. This is also so after a click on a channel in the side bar.
**A user notices:** in Slack one opens a channel and types. Here one click into the field comes first, every time.
**Interface:** `canvas.focus()` from `useSurface`, and `<Surface autoFocus>`.

## 3. The height of a surface

The height is fixed: `100dvh - 12rem`, or a number of pixels. Below a channel without links about 90 pixels stay empty.
**Interface:** `<Surface height="fill">`, as high as the page leaves room.

## 4. Links and downloads out of a surface

The frame may neither open an address nor save a file. A link in a message and a file take a dialog of the page and a second click.
**Interface:** `surface.open(address)`, opened by the page in a new tab, and `surface.download(name)` for a file the page handed over.

## 5. Rooms in the search of the cloud

`mod+K` belongs to the cloud, also while a surface has the focus. In Slack it jumps to a conversation. Entries of `acloud::search` hang on grants of the plugin; copying the members of rooms into grants would show rooms to people who were removed elsewhere, so this was not done. The plugin uses `Ctrl/⌘ J` in a room and `K` elsewhere.
**Interface:** rooms as entries of the provider of the chat, or `<Page find={options}>` that adds entries of the plugin to `mod+K`.

## 6. Sending as the person at a later time

**Missing:** only a request of a person reaches rooms. A job gets no access.
**A user notices:** "Schedule message" does not exist.
**Interface:** `chat::send_at(room, message, at)`, kept by the server, with a list and a way to take it back.

## 7. Channels that anyone may join

**Missing:** rooms are private. The plugin offers a listed channel and a request to join that a member grants.
**A user notices:** joining a channel needs somebody else, in Slack it is one click.
**Interface:** `NewRoom { listed: true }`, `chat::listed()`, `chat::join`.

## 8. Lists the server knows already

Mentions of the person across rooms, files of a room, pinned events, and `Notify` in the room list. The plugin reads the newest messages of the newest rooms instead, so old mentions are missing.
**Interface:** `chat::mentions(after)`, `chat::files(room, after)`, `Room::notify`.

## 9. The other person of a direct message

`Room` has a name but not who the other person is. Their status is shown only after the room was opened.
**Interface:** `Room::person: Option<String>`.

## 10. Counts in the side bar

`NavItem` has a label, an icon and a colour, but no count and no strong text. The plugin writes the count into the label: `fleet (2)`.
**Interface:** `NavItem count strong`.

## 11. Files of a message without a copy

A page cannot show a file of a room. The plugin copies it into its own storage for a day.
**Interface:** `page.chat_media(name, uri)`.

## 12. The stand-in differs from the server

Room kinds (`direct`, `room` instead of `dm`, `group`), the key of mentions in the content, and whether a thread holds its first message.

## 13. Smaller things

- Shortcuts with `mod` and a letter, and `escape`, while typing.
- Do not disturb for all plugins at once.
