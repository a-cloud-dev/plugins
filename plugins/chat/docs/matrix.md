# Matrix and encrypted chats: design

Accepted on 25 December with changes, they are worked in. Nothing of the platform is built before its own review. What was tried is marked *tried* (25 December, Chromium 159, a.cloud `platform2/core-fixes`), the rest is read or planned.

## 1. What the platform needs (takes the place of request 37)

One change to 37: **no exchange of a password for a token.** Matrix now has OAuth 2.0 with PKCE. A person signs in on the page of a.cloud, with passkey and second factor; neither Chat nor the program sees the password.

| Piece, in general words | Who else | First version |
| --- | --- | --- |
| **A. Sign-in for programs.** a.cloud is an OAuth server: a program registers, the person agrees on a page that names program and device, short tokens that renew, an end for each. Code with PKCE only; plugin paths take `Bearer` | tools for agents: `mcp` already points to such a server, there is none; calendar programs | needed |
| **B. Paths of a protocol.** `_matrix` and its well-known word are free to claim (37.1); a path may be `open`, asked as nobody, with a limit for each address (37.2); the path as it was sent (37.6) | a public feed, a booking page | needed |
| **C. An answer that waits** up to 30 s without an instance or a transaction (37.4). At most three waiting programs for each person, the oldest is answered at once when a fourth comes | watching a folder, a long job | needed: programs ask again at once, forever |
| **D. Other addresses.** `any_origin`, only with `Bearer`, never with cookies (37.5) | a page of a company that reads its own calendar | only for Element Web at another address. Element X does not need it |
| **E. A device has ended**: an event with its id, from sign-out, a taken back token, a locked account (37.7) | whoever keeps something for a device | needed |
| **F. A store on this device**, see 3 | writing without a network in Notes or Documents; whatever is too private for the server | needed for step 2, not for step 1 |
| **G. Results from the device** for the search over everything: an open page answers a query itself, the shell shows it under the app's name, nothing of it is sent | open documents, unsaved drafts | design only |

37.7, the password once more, falls away: with OAuth the program sends the person to a page of ours to replace their keys.

**Order for the review:** B, then A, C, E. A is the delicate one and general enough to be worth it without Matrix. If A is too much now: 37.3 with app passwords made by hand (Element X takes passwords too, read in a forum, not tried). I advise against it: people would type the password of the cloud into any program.

**On the first day:** Element X needs A, B, C, E; Element Web also D. **Missing at first:** notices on a phone while Element X is closed. They would go through the sender of its maker, who then learns when somebody gets a message.

## 2. Who may do what

- **A program may, our page not:** make rooms and send kinds of messages we do not draw; we show "not shown here".
- **Our page may, a program not:** teams, planning, search in open chats, urgent messages, tags, who may see a hidden channel.
- **Ends at once:** each request asks token, account and membership anew, nothing is cached. A waiting answer asks again before it is sent. Who is removed from an encrypted chat gets no key for the next message.

## 3. Encrypted chats in our page

**Tried in our own surface, in a real a.cloud:** storage of every kind is refused (`localStorage`, IndexedDB, caches, files). Random numbers, `crypto.subtle`, Wasm and workers run. There is no network, so opened text can only leave through our page.

**Library:** `matrix-sdk-crypto` 0.21.0 with `vodozemac` 0.12.0, Apache-2.0. The build for the browser (`matrix-sdk-crypto-wasm` 19.3.1) is 4.9 MB, 1.3 MB sent. It keeps keys in memory or IndexedDB and nothing else, so it does not fit. The Rust library takes a store of ours by a public trait (about 45 functions). *Tried:* such a build, with a store in memory and the functions we need most, is 1.8 MB, 0.44 MB sent; complete, with our store and the way back, it is 3.2 MB, 0.69 MB sent, and a surface may already carry it in `surface/assets`. We write a store, no cryptography. *Tried:* it talks to matrix-js-sdk over our own server, in both directions, also after a lost device.

| *Tried*, two devices, one message | This computer | Four times slower |
| --- | --- | --- |
| Start the library | 20 ms | 42 ms |
| Seal / open | 0.15 / 0.3 ms | 0.9 / 1.9 ms |

*Tried* in our real surface, in a real a.cloud, two people in Chromium, their requests answered by our real tables: loaded in 35 ms, opened in 20 ms, one message sealed in 1 ms; four times slower 103, 122 and 6 ms. Both read each other after the library was opened anew, and the word nobody else uses is in no request of the page or of the keys. That was with a store in memory.

*Tried again on 29 December* with `surface.store` of a.cloud `59ca597ca`, one person in Chromium at a desk, the other in Firefox at 390 pixels, and WebKit as a second device: first chat, files, reload, two tabs writing at once, sign-out with and without a recovery key, a second device let in by comparing signs, a device removed, the store emptied, closed and full, Chat brought back to 0.3.8 and forward again, the app removed and installed again. Ten words nobody else uses were searched for in all requests, a whole copy of the database (3,854 tables), 221 stored files and logs: none found. The export of a person's data was not tried. A real phone was not tried.

**What that taught the page:** a message is "from a device nobody vouched for" until we have asked who its sender is; so the page asks for the people of a chat before it opens the first message, or it would mark honest ones. After 100 messages the key of a room changes, so the page prepares before each message, not once.

**F, the store on this device.** `surface.store`: `get` (several names at once), `change` (puts and deletes, all or none), `keys`, with bytes as values, and `lock(name)`, because two tabs are one device. The shell keeps it in IndexedDB under app and person, names it itself, seals each value with a key the browser does not give away, and throws that key away at sign-out. A limit for each app, and an honest answer when the browser has emptied it. No query, no index, no order.

| What happens | The store | What the person sees in Chat |
| --- | --- | --- |
| Sign-out | emptied | before it, if no recovery key was saved: a sentence that says so. After it: enter the key, or use another device |
| The person ends this sign-in elsewhere | emptied when the page opens next | the same |
| The person removes this device in Chat | Chat empties it itself | the same |
| The browser threw it away (`emptied`) | only `clear()` begins anew | "This browser has forgotten your encrypted chats", the messages are still there, one button |
| `damaged` | taken as lost | the same, with its own reason |
| Private window, no network at the first use, app switched off (`unavailable`) | closed, not lost | "Your chats are safe", try again; never a new beginning |
| `full` | nothing is written | Chat first throws its index of words away and tries once more; then it says that nothing was sent |
| Another person signs in, the session is over (`ended`) | closed | load the page again |
| An older version of Chat without the store, then the new one | kept | nothing to do |

**What our store taught:** the library saves a new channel and the room key in it in two writes; a tab that closes in between loses the key. So `sealed/` gathers a whole step into one change, and nothing is sent before that is kept. A tab that another one has overtaken writes nothing until it has read again. The tests break a talk of two devices at every single write, before and right after it: nothing lost, no key used twice.

**What people see.** A new chat with one person has "Encrypted", a lock stands in its head. At the first one: "Save your recovery key. Without it, old messages are gone when you lose this device", copy or save, one step. A new device asks for the key or for another device. A new device of the other person is a line in the chat. **A device its own person has not signed gets no keys, and what it says is marked**; so a device the server slips in reads nothing. If their identity itself is new, we ask before the next message goes out. Once encrypted, always encrypted: the device remembers it, whatever the server says, and an open message in such a chat is marked. The server takes only sealed messages there, from our page and from every program: no text, no draft, no poll, no change, and no readable field beside the sealed one.

**What the server still knows:** who writes to whom, when, how much, which message is answered, and the reaction, which Element also sends open. **What it no longer gets:** drafts, words in notices, previews, "Later", reports, and pasted links are not looked up. **What encryption here cannot do:** the server also delivers the page. Whoever controls it could deliver a bad one; Element X does not have this hole.

**The proof:** a walk through the page with a word nobody else uses, in message, file, draft, search and a provoked error. Then it is searched for in every request, all tables, the log, the notices, what the app writes about errors, the export of a person's data and the backup. For the ways to write it stands: `tests/suite/open_text.rs` tries each one and searches all tables.

**The name of the cloud.** Every person, room and key carries it (`@7:cloud.example.org`), so it can never change. It is the host of the public address at the moment encrypted chats are first used after the switch, kept in one row of `cloud_name`; from then on only this row counts. Refused, so that nothing is sealed under a name that cannot last: an IP address, a name without a dot, and names that end in `invalid`, `test`, `example`, `localhost` or `local`.

*A port.* Matrix allows one in a name (`host:8443`), and other servers then go straight to that port, for ever. We leave it out: a port belongs to the set-up of today, the name to all keys. Other servers find the cloud under its host at 443 through `/.well-known/matrix/server`; where 443 is taken, an SRV record (`_matrix-fed._tcp`) names any port. Two clouds on one host that differ only in the port would share a name, so they must not both speak to other servers.

If the address changes later, chats, keys and devices go on under the old name. Before other servers are connected, the old host must still answer the well-known request, or the administrator is told that they cannot reach us.

## 3b. What this protects from, and what not

**Protected:** the words, the names and the contents of files in an encrypted chat, against
- whoever reads the database, the files, the logs or a backup of the server;
- an administrator who uses what the interface offers, the closed account of the other person included;
- a server that changes a message: it does not open;
- a server that shows a message a second time, also written with other bytes, or gives it another time or sender: a line says so. A message is known by the session and the number inside it, on every device that has read the first one, for the last 200 sessions of a chat;
- a server that adds a device to a person: it gets no keys, and what it writes is marked;
- a server that puts somebody else or a third person into a chat: this browser remembers with whom the chat is, sends nothing and asks. In a new chat it is the one you chose, whoever the server answers with. It also asks when a new person carries the name of somebody you already write with;
- a server that swaps a whole person's keys after the first contact: we ask before the next message goes out, also when this browser has lost its own keys in between;
- a server that says this device has ended or shows no identity for you: the keys go, what is known about chats and people stays, nothing waiting is sent, and no new identity is made without a yes;
- a server that says an encrypted chat is an open one, or a group or a channel: this browser remembers it and writes no text, draft or file there. The Files tab takes no file and forwarding offers no chat before they know which chats are closed, and every file is checked before it is uploaded. That waiting ends where the server says that encrypted chats are switched off, see below;
- another person who signs in in the same browser.

**Not protected:**
- **The page itself comes from the server.** Whoever controls it, or a.cloud, or this app's package, can deliver a page that reads along. Encryption in a web page protects from a curious server, not from a hostile one that is patient. Element X does not have this hole.
- **The first contact.** The keys of a person are believed the first time they are seen. People cannot yet compare signs with each other, only with their own devices.
- **A device in foreign hands.** Whoever sits at the unlocked browser reads everything. The store is sealed on the disk with a key that this browser also holds.
- **The recovery key.** Whoever has it and the sign-in, or a copy of the database, reads all messages so far.
- **Restored messages.** The backup is sealed with a key the server knows the public half of, and its entries are not signed. Whoever writes into the database can add a message that opens as if restored. A line above restored messages, and above such results of the search, says that the writer cannot be proven. The library has no signed backup yet.
- **What stands around a message.** Order, time, names of people, whether something is missing or an older change is shown as the last one: that is the word of the server. That a message answers or changes another one comes only from inside the encryption; what the server writes beside it is thrown away. But the numbers of the messages were given by the server, so it can still say which message carries the number. A change that cannot be opened leaves the first words with "edited, not readable here".
- **What this browser has forgotten.** Signing out, or a browser that empties its store, also forgets with whom the chats were and whose keys were seen. After that every person is a first contact again. Before signing out one sentence says so; a server that ends the sign-in or removes the app does it without a word. *Better, not built:* keep this memory on the server, sealed under a key made from the backup key. The library offers nothing for it, and we do not write our own.
- **A new chat in place of the old one.** Two chats with the same person, one open and one encrypted, are normal here. If the encrypted one is hidden, only its missing lock tells.
- **The past, if one key is lost.** A key of a room opens up to 100 messages. With the recovery key saved, all keys of rooms lie sealed on the server.
- **What the other person does** with what they read.

**What the server sees all the same:** who writes to whom and when; how long a message is, about; which message answers which; reactions; who deleted what; who has read up to where, and who is typing; that there is a file, its size, and when it was fetched; the devices of each person with browser, system and last use; the name and title of the chat as in every other chat. When the search on the device finds something, the server learns which messages are fetched for it. File names, kinds of files, words of drafts and what is searched for it does not see.

**What an encrypted chat cannot do:** calls, polls, the assistant, previews of links, "Later", reminders, forwarding, the search over everything, commands. A file cannot go with the very first message, and a picture opens by saving it, not in the viewer of the page.

### Where a security reader should look first

1. `surface/sealed/memory.ts`, `gate.ts` and `doubts.ts`: what this device knows about a chat, its person and the identities. Only the person changes it.
2. `surface/sealed/calls.ts`: the one gate. Every call of the page with words goes through `sealedCall`; a path that carries words and is missing in `WORDS` would send them open. `guardedCall` is the same gate for a chat the server calls open.
3. `src/sealing.rs`, `is_open()`: which requests of the Matrix interface the page may make, and `takes_open_text` in `src/actions.rs` with `tests/suite/open_text.rs`: that no program and no page writes open text into an encrypted chat.
4. `sealed/src/policy.rs`, `company.rs` and `desk.rs`: to whom room keys are given (only devices their person signed), and when an identity counts as new. No cryptography is ours, but this choice is.
5. `sealed/src/gather.rs`, `shelf.rs` and `surface/sealed/desk.ts`, `steady()`: one step, one write, one lock over all tabs. A key used twice after a broken write would be the worst fault here.
6. `surface/sealed/recovery.ts`: the order when a recovery key is made, and what the server keeps of it.
7. `surface/sealed/files.ts`: name and kind come from inside the encryption, the address must be the one the server offered, only PNG, JPEG, GIF and WebP are drawn, all else is only saved.
8. `surface/sealed/shape.ts` and `content.ts`: what somebody else wrote decides what is drawn; a wrong shape is one unreadable line.

### What we are not sure of

- If the store cannot be read (`unavailable`, `ended`), Chat cannot tell whether a chat was encrypted. Every chat, whatever kind the server names, then stays closed until the person presses "Write anyway" in it, once per chat and visit. In a private window that press is all there is. Nobody is asked who has no keys of encrypted chats on this server, or while the switch is off: both are the word of the server. So a server that lies can leave out this question, but only where the store cannot be read as well.
- The page outside the drawn chat (forwarding, the Files tab) learns from it which chats are closed. Loaded directly on a phone at the Files tab, it does not know yet, takes no file and points to the chat. While encrypted chats are switched off it takes files at once, as nobody shall notice a switch that is off. The switch is the word of the server: one that lies about it and also calls an encrypted chat an open one gets a file that is added on a phone in a directly opened Files tab. As soon as the chat was drawn once in this visit, what the browser knows holds again.
- A build without the key library opens no encrypted chat and offers none. It cannot become a package: `acloud-plugin` stops because `plugin.toml` names the switch and the code has none. Where encrypted chats were used before, Chat says that they are not available in this version; nothing is deleted.
- A file is tied to the next encrypted message its sender sends. If a program sends a file at the same moment, the message shows the name without the file. Nothing gets out, but a file can be lost.
- An older version of Chat that is brought back does not know that a chat was encrypted in this browser. The server still takes only sealed messages there.
- Sizes are not hidden: a known file can be recognised by its length.
- We rely on the shell for the store (key, separation of people, emptying) and have not reviewed it.
- The key library is built by the release from pinned sources, and `sealed/built.sha256` says for each platform which files must come out. Different platforms give different files, so the one in the package can only be repeated on x86_64 Linux.

## 4. Search on the device

An index of words in sealed parts of 5,000 messages, newest first. New messages go into a small open part. It holds numbers, not texts; what is found is fetched sealed and opened. Open chats are searched on the server as today; one list, by time.

| *Tried*, invented messages, 12 words each | 10,000 | 100,000 |
| --- | --- | --- |
| Build the index, this computer / four times slower | 0.1 / 0.5 s | 1.0 / 3.8 s |
| One search, slowest of five | 1 / 6 ms | 12 / 51 ms |
| Size, sealed | 0.25 MB | 2.5 MB |
| After a loss: fetch and open all, reckoned | 4 MB, 3 / 19 s | 44 MB, 30 / 190 s |

The module itself stands in `surface/sealed/`, with the place of every message in it: 100,000 messages in 1.8 s and 3.1 MB, a search at most 15 ms, in Node.

So the index is cheap and opening is dear: it runs in a worker, in steps, while the page is open, and the search says "Back to 3 March". "Slower" is a brake in the browser. A real phone, Safari and Firefox were not tried.

## 5. Order of work

1. **Now, without the platform:** the library with a store behind an interface, tested with two devices and a lost one; index and search; keys and sealed messages through our own routes; the walk of the proof. All behind a switch that stays off until the administrator turns it on.
2. With F: the page as in 3, on a phone too. 3. With A, B, C, E: Element X, then with D Element Web, real programs in one room with us.
4. Other servers: a design of its own, after the review of 1 to 3.

## Questions

Answered: A is an OAuth server, designed by the lead after the release. Reactions stay open, and we say so where one reads about encryption.

For the owner, with pictures of the page. Until then I go on with my answer:

1. Are new chats of two encrypted by default? *Off, one switch of the administrator.*
2. Notices for closed programs through the sender of their maker? *No.*
3. Nobody, no administrator either, can open an encrypted chat without its keys. Right for a company? *Yes, and the switch says it.*
