# What the chat needs from the platform

Each entry says what is missing, what a user notices today, and the interface the plugin would use. What costs users most comes first. Nothing here is worked around in the plugin.

**Delivered and taken up:** with SDK d71ddcb 1 the narrow side bar, 2 the times, 3 the focus, 4 the height, 5 links and downloads, 11 the counts, and `theme.dark` of 14; with SDK caa4e90 20 the card above the page, 21 the window that stays, 22 the bar from 720 px, heads that fit, and `useNarrow`. 18 the list column is there; it stands beside search, saved and new messages. Beside a conversation our list stays in the surface, because it folds groups, has a menu per line and changes with what is typed without asking the server. The numbers of the others stay.

**Taken over by the app** with rooms and messages in our own tables (2026-12-24): 7 sending later, 8 channels anyone may join, 9 lists of mentions and files, 10 the other person of a direct message, 12 files without a copy, 13 the stand-in.

## 32. A change reaches an open page only after 200 ms

Asked for is that others see a message in under 100 ms. Measured on 69ade351 as a release build, two browsers, a room with 100,000 messages, 15 messages: **360 ms** from sending until it stands in the surface of the other (345 to 377). Of that saving takes 60 ms, `GATHERING` in `server/src/http/handlers/plugin_watch.rs` always 200 ms, and asking for the page and drawing it 100 ms.

Wished, the small step: the first change goes out at once, and only what follows within 200 ms is gathered. That alone gives about 160 ms, for every plugin.
Wished, the whole step: a change may carry a few KB of data, and the page or surface gets it without asking again: `live::told(&resource, &value)`, received like a subject the page watches. Who may see the page of the subject gets it. A board, a list with ticks or a counter would use the same.

Also: `live::changed` takes one subject for each call. A message in a room of 300 people makes 301 calls. Wished: `live::changed_all(&[..])`.

## 33. Search by a part of a word

"harb" must find "harbour". Without an index for parts of words each search reads all messages the person may see: 130 ms with 100,000, ten times that with a million. Wished: `#[index(parts)]` on a text column (`gin_trgm_ops`), also in the database of the tests.

## 34. Notifications of a conversation

- `withdraw` takes a notice back for everybody. When one person has read a room, the notice in **their** bell should go, on all their devices. Wished: `withdraw_for(&people)`.
- A notice needs a thing that each reader may see, and a thing holds at most 200 shares. A channel has more people than that, so each conversation is shared with everybody and the app alone decides who gets a notice. Wished: a notice about a thing whose readers the plugin itself decides.

## 35. Space for the files of messages

One plugin keeps at most 5 GiB. 200 people who send each other pictures fill that in a few months. Wished: the limit is set by the administrator for each app, with the space used shown there, and a warning before it is full.

## 36. Two lists of columns in `#[table(..)]`

`#[table(index(room, position), index(room, blob))]` makes clippy report `duplicated_attributes`, because the column stands twice. Wished: the derive hides the lists from the lint, or takes them as `index = "room, position"`.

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

Done on 2026-12-24: `src/datebook.rs` calls `calendars`, `between`, `plan` and `cancel` of the calendar app (its commit `bac76b7`) and hears `DATES_CHANGED`; `acloud::collections` is gone from chat. Without the calendar the page says so and keeps "Meet now" and "Join with a link". When `acloud::caller()` comes, our name goes away as the first argument.

Tried on 73fdd82f with the real calendar app beside chat and two people: a planned meeting stands with the guest after 0.5 s and is gone 1.7 s after it was called off, both without loading again.

**Changing a meeting** is done, with `meeting` and `change` of the calendar app (its commit `fe5f490`): only what a person touched is sent. The guest sees the new name after 1 s.

**Wished from the calendar app:** `busy(people: Vec<String>, from: i64, to: i64) -> Result<Vec<Busy>>` in `dates`, with `person`, `is_visible` and the taken spans. `src/schedule/busy.rs` there knows it already. Then the form for a meeting says under each guest whether the time is free, as Teams does; today it says nothing. We do not work it out ourselves: only the calendar knows who may see whose times.

## 30. A call to an optional app that is missing answers 403 for the whole page

The guide says: "The call then answers that the plugin is not there, and you can go on." On 73fdd82f the server ends the whole request instead: `route` in `crates/runtime/src/hop.rs` asks the authorizer first, that denies without an edge, and `Error::Denied` traps the guest. So "Calendar" in chat is "No access" (403) as long as no calendar offers the functions; everything else in chat works. A plugin cannot catch that. In the tests of the SDK the same call answers `Unavailable`, and our page for it is there.

Wished: an unbound optional import answers `failure.unavailable` to the caller.

Also seen: the calendar installed **after** chat was not bound until chat was installed again. Wished: a new app binds the optional imports that wait for it.

And: an optional app whose functions have another shape than expected blocks the installation ("between does not match between"), in both directions, so neither of the two can be renewed first. Wished: such an app counts as missing.

## 31. Names that an `export` module cannot use

A `struct Guest` in `#[acloud::export]` clashes with the generated trait `Guest` (E0574, E0782, pointing at the attribute), and a type `Plan` beside a function `plan` clashes in the description. Wished: other generated names, or an error that says which name is taken.

## 6. Rooms in the search of the cloud

`mod+K` belongs to the cloud, also while a surface has the focus. In a chat people expect it to jump to a conversation. Entries of `acloud::search` hang on grants of the plugin; copying the members of rooms into grants would show rooms to people who were removed elsewhere, so this was not done. The plugin uses `Ctrl/⌘ J` in a room and `K` elsewhere.
**Interface:** rooms as entries of the provider of the chat, or `<Page find={options}>` that adds entries of the plugin to `mod+K`.

## 14. Smaller things

- Shortcuts with `mod` and a letter, and `escape`, while typing.
- Do not disturb for all plugins at once.
- A `Surface` shows nothing until its frame has loaded, a white area on a slow line. A quiet sign of loading after half a second, drawn by the core.
- In `Calendar` the spoken name of a day and of an entry does not hold the words one sees (axe, `label-content-name-mismatch`): the time is spoken in another form than it is written.
- A `NavItem` with a `count` in the strip is spoken as "Chat, 1" but written the other way round (axe, `label-content-name-mismatch`).
- For screen readers: a page with `fill` has no heading of the first level, although it has a `title`, and the frame `/plugin-realm` has no `lang`.

## 15. A page that hears, sees and talks to an entered server

**What the app does itself now** (2026-12-24): who may enter a call, a pass for one minute and this call only, ringing, declining, silencing, removing, ending for all, one call at a time for each person, missed calls and history. It uses `[servers.media]`, `[signing.media_key]`, `secrets::sign_jwt` and `bearer_signed`, and commands to the media server go as jobs. Nothing of `acloud::calls` or `CallRoom` is used. `POST /call/{room}/pass` answers address, place, identity and token.

**Missing, so that people hear and see each other**, all three in general words, a recorder, a scanner of codes or a remote desktop needs the same:

1. **Devices in a surface.** `[surface] devices = ["camera", "microphone", "screen", "speaker"]` with a reason for each, approved by the administrator; the browser then asks the person. Today the surface has `camera=(), microphone=(), display-capture=()` and its frame allows only `fullscreen; clipboard-write`.
2. **A surface may reach servers the administrator entered.** `[servers.media] browser = true` puts `wss://` and `https://` of this server into `connect-src` of our surface, nothing else. Today it is `'none'`.
3. **A surface that lives on** while the person walks to other pages and apps: small, always reachable, and one at a time. `DockWindow` does this for elements of the page, not for a surface.

Also: sound that plays without a click before, for ringing. And a webhook whose secret is a `[signing]` key the administrator typed (`[webhooks.media] key = "media_key"`): the media server signs its reports with that same key, so "in a call" would be right at once when somebody loses the line. Today the page says every 40 seconds that it is still there.

The symbols of the kit have no microphone, camera or screen; "Mute" uses `offline` until then.

**In a later step of ours:** raise a hand, reactions, captions, breakout rooms. Waiting room, background and recording need the three points first.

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

## 37. Served paths for programs that bring their own way to sign in

Needed for step 4 (Matrix programs). `#[acloud::serve]` in 69ade351 fits CalDAV, where every request carries `Basic` with an app password. Read in `served/mod.rs`, `served/rules.rs` and `crates/plugins/src/served.rs`; seven things stand in the way, all in general words:

1. **The root.** `_matrix` is in `CORE_ROOTS`, and so is the well-known word of Matrix if it stands in `CORE_WELL_KNOWN`. Both have to be free for a claim when the core gives them up.
2. **Paths before the sign-in.** `[[serves]] path = "/x/login" open = true`: a program asks for the versions, the ways to sign in, and signs in, all without a header. The app gets such a request as nobody, with a limit for each address by the platform.
3. **An app password in exchange for a token.** The app calls `acloud::programs::sign_in(name, password, device)` and gets a token of the platform; later requests come with `Authorization: Bearer` and arrive as this person, with the id of the device in the request. Sign-out ends the token, and it stands in the person's list of app passwords. The app never keeps a password or a token itself.
4. **An answer that waits.** A program asks "what is new since X" and stays on the line for up to 30 seconds. The app would answer `Response::wait_for("topic", seconds)`: the platform holds the line without holding an instance or a transaction, and calls the app again when the topic is sent or the time is over. Without it a program asks again at once and forever.
5. **Pages of other addresses.** A program in the browser at another address needs `Access-Control-Allow-Origin` and an answer to `OPTIONS`; `sec-fetch-site: cross-site` is refused today. `[[serves]] any_origin = true`, only sensible together with `Bearer`, never with cookies.

6. **The path as it was sent.** `Served.path` is decoded as a whole. The names of keys in a backup are base64 and hold a `/`, sent as `%2F`; once decoded, nobody can tell it from a border between two parts. A second field with the raw path is enough.
7. **The password once more, and the end of a device.** Before a person replaces the keys that sign for them, a program sends the password again: `acloud::programs::confirm(password)` with the limits of the platform. And an event when the token of a device ends, so that its keys go too.

**Until then:** the protocol is built and tested as plain code that knows no server, and `programs::answer(ask, device, (server name, address))` answers it from our tables. Two real programs walk through it in a test. Only the path is missing.

## 38. The bar of a page on a phone

Seen at 375 px with a.cloud 805397b1, an open conversation with `Page fill`, `AppHeader` and an open `ListColumn`. One bar, the way back and the search of this conversation work well there.

1. **The bottom bar stays.** Below an open conversation it takes 57 of 812 px from the messages, although the arrow leads back to where it belongs. A `FileBar` puts it away. Wished: a page can say so, or it goes when an open `ListColumn` has a way back.
2. **An icon button cannot stay.** Only a button with words does, the rest goes under "More". Calling is the most used action of a chat, so our call buttons stand in the row of the tabs. Wished: one `IconButton` may stay, there is room beside a short name.
3. **A shrunken `DockWindow` lies on the bottom bar.** While a call runs, its bar hides the words of the five entries on every page. Wished: it stands above the bottom bar.
