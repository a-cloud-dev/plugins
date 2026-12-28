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

*Tried* in our real surface, in a real a.cloud, two people in Chromium, their requests answered by our real tables: loaded in 35 ms, opened in 20 ms, one message sealed in 1 ms; four times slower 103, 122 and 6 ms. Both read each other after the library was opened anew, and the word nobody else uses is in no request of the page or of the keys. The store was still in memory. Firefox, Safari and a real phone were not tried.

**What that taught the page:** a message is "from a device nobody vouched for" until we have asked who its sender is; so the page asks for the people of a chat before it opens the first message, or it would mark honest ones. After 100 messages the key of a room changes, so the page prepares before each message, not once.

**F, the store on this device.** `surface.store`: `get` (several names at once), `change` (puts and deletes, all or none), `keys`, with bytes as values, and `lock(name)`, because two tabs are one device. The shell keeps it in IndexedDB under app and person, names it itself, seals each value with a key the browser does not give away, and throws that key away at sign-out. A limit for each app, and an honest answer when the browser has emptied it. No query, no index, no order.

| What ends | What happens to the store, a test for each |
| --- | --- |
| Sign-out | emptied; said before, if no recovery key was saved |
| The session ran out | kept for the same person |
| The device was ended elsewhere | emptied when the page opens next |
| Another person in the same browser | never reaches it |

**What our store taught:** the library saves a new channel and the room key in it in two writes; a tab that closes in between loses the key. So `sealed/` gathers a whole step into one change, and nothing is sent before that is kept. A tab that another one has overtaken writes nothing until it has read again. The tests break a talk of two devices at every single write, before and right after it: nothing lost, no key used twice.

**What people see.** A new chat with one person has "Encrypted", a lock stands in its head. At the first one: "Save your recovery key. Without it, old messages are gone when you lose this device", copy or save, one step. A new device asks for the key or for another device. A new device of the other person is a line in the chat. **A device its own person has not signed gets no keys, and what it says is marked**; so a device the server slips in reads nothing. If their identity itself is new, we ask before the next message goes out. Once encrypted, always encrypted: the device remembers it, whatever the server says, and an open message in such a chat is marked. The server takes only sealed messages there, from our page and from every program: no text, no draft, no poll, no change, and no readable field beside the sealed one.

**What the server still knows:** who writes to whom, when, how much, which message is answered, and the reaction, which Element also sends open. **What it no longer gets:** drafts, words in notices, previews, "Later", reports, and pasted links are not looked up. **What encryption here cannot do:** the server also delivers the page. Whoever controls it could deliver a bad one; Element X does not have this hole.

**The proof:** a walk through the page with a word nobody else uses, in message, file, draft, search and a provoked error. Then it is searched for in every request, all tables, the log, the notices, what the app writes about errors, the export of a person's data and the backup. For the ways to write it stands: `tests/suite/open_text.rs` tries each one and searches all tables.

**The name of the cloud.** Every person, room and key carries it (`@7:cloud.example.org`), so it can never change. It is the host of the public address at the moment encrypted chats are first used after the switch, kept in one row of `cloud_name`; from then on only this row counts. Refused, so that nothing is sealed under a name that cannot last: an IP address, a name without a dot, and names that end in `invalid`, `test`, `example`, `localhost` or `local`.

*A port.* Matrix allows one in a name (`host:8443`), and other servers then go straight to that port, for ever. We leave it out: a port belongs to the set-up of today, the name to all keys. Other servers find the cloud under its host at 443 through `/.well-known/matrix/server`; where 443 is taken, an SRV record (`_matrix-fed._tcp`) names any port. Two clouds on one host that differ only in the port would share a name, so they must not both speak to other servers.

If the address changes later, chats, keys and devices go on under the old name. Before other servers are connected, the old host must still answer the well-known request, or the administrator is told that they cannot reach us.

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

1. **Now, without the platform:** the library with a store behind an interface, tested with two devices and a lost one; index and search; keys and sealed messages through our own routes; the walk of the proof. All behind a switch that stays off, as without F every reload would lose the keys.
2. With F: the page as in 3, on a phone too. 3. With A, B, C, E: Element X, then with D Element Web, real programs in one room with us.
4. Other servers: a design of its own, after the review of 1 to 3.

## Questions

Answered: A is an OAuth server, designed by the lead after the release. Reactions stay open, and we say so where one reads about encryption.

For the owner, with pictures of the page. Until then I go on with my answer:

1. Are new chats of two encrypted by default? *Off, one switch of the administrator.*
2. Notices for closed programs through the sender of their maker? *No.*
3. Nobody, no administrator either, can open an encrypted chat without its keys. Right for a company? *Yes, and the switch says it.*
