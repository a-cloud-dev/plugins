# What the chat needs from the platform

Each entry says what is missing, what a user notices today, and the interface the plugin would use. What costs users most comes first. Nothing here is worked around in the plugin.

## 1. Times of messages are wrong on the real server

**Fault:** the server hands `origin_server_ts` out as it is, in milliseconds (`crates/core/src/capabilities/chat/fold.rs`, `at: row.origin_server_ts.unsigned_abs()`). The SDK reads the number as seconds (`crates/acloud/src/host/wasm/chat.rs`, `fn time(seconds: u64)`). The value is cut to the last possible moment.
**A user notices:** every message carries "31 December 9999, 23:59". Days are not told apart, and rooms cannot be sorted by time. The same holds for `Receipt::at`. The stand-in of the tests gives seconds, so no test sees it.
**Interface:** one unit on both sides, written into `chat.wit`. The plugin needs no change.

## 2. Sending as the person at a later time

**Missing:** only a request of a person reaches rooms. A job gets no access.
**A user notices:** "Schedule message" does not exist.
**Interface:** `chat::send_at(room, message, at)`, kept by the server, with a list and a way to take it back.

## 3. Channels that anyone may join

**Missing:** rooms are private. The plugin offers a listed channel and a request to join that a member grants.
**A user notices:** joining a channel needs somebody else, in Slack it is one click.
**Interface:** `NewRoom { listed: true }`, `chat::listed()`, `chat::join`.

## 4. Lists the server knows already

Mentions of the person across rooms, files of a room, pinned events, and `Notify` in the room list. The plugin reads the newest messages of the newest rooms instead, so old mentions are missing.
**Interface:** `chat::mentions(after)`, `chat::files(room, after)`, `Room::notify`.

## 5. The other person of a direct message

`Room` has a name but not who the other person is. Their status is shown only after the room was opened.
**Interface:** `Room::person: Option<String>`.

## 6. Counts in the side bar

`NavItem` has a label, an icon and a colour, but no count and no strong text. The plugin writes the count into the label: `fleet (2)`.
**Interface:** `NavItem count strong`.

## 7. Files of a message without a copy

A page cannot show a file of a room. The plugin copies it into its own storage for a day.
**Interface:** `page.chat_media(name, uri)`.

## 8. The stand-in differs from the server

Room kinds (`direct`, `room` instead of `dm`, `group`), the key of mentions in the content, and whether a thread holds its first message.

## 9. Smaller things

- Shortcuts with `mod` and a letter, and `escape`, while typing.
- `RichText`: inline code and quotes.
- A room as an entry of `mod+K`, without a copy in the plugin.
- Do not disturb for all plugins at once.
