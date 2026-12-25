# Chat, next iteration: Matrix and encrypted chats

Decided by the owner on 2026-12-25. For Plugin Chat. It comes after the round before the release and is not part of that release: work on the branch `app/chat-matrix`, keep `app/chat` ready to be released, and bring mended faults to both.

## What people get, in this order

1. **Programs like Element** sign in with their a.cloud account and see the same rooms, messages and read marks as our own page.
2. **Encrypted chats between two people, in our own page.** Written, read, searched, with files. Teams and channels stay as they are, so search and assistant work there.
3. **People on other Matrix servers.** The administrator turns it on; it is off by default. Begin only when 1 and 2 are done and reviewed.

The model for how it feels is Teams for the chat and Element X for everything about keys. Nobody has to know what a key is.

## Rules that do not move

- **No cryptography of our own.** Use what Element itself uses: `vodozemac` and the crypto crate of `matrix-rust-sdk` with its build for the browser. Check licence, version and size at the source before you take it, and write them down.
- **Keys and readable text of an encrypted chat never reach the server**, not in a log, a notice, a draft, a preview, a search query or an error either. A test proves it: the server sees nothing but sealed bytes for a whole walk through the page.
- **Encryption is never turned off without a word**, also not by the server. A new or unknown device of the other person is shown.
- **What is lost is said before it is lost:** a recovery key when somebody begins, in one step, and a plain sentence what happens without it.
- Matrix logic stays in Chat. The platform gets only pieces that a second, different app would use too.

## Step 1: write before building

Send a design of at most two pages (`plugins/chat/docs/matrix.md`), with answers to:

- Your request 37: the smallest set of general pieces, and what of it can be left out for a first version. Paths before the sign-in and tokens for programs are the most delicate part of the platform. **Nobody builds them before I have reviewed the design**, and a security reviewer reads the code afterwards. Say for each piece who else would use it.
- Which of the seven points Element X and Element Web need on the first day.
- What a program may do that our page may not, and the other way round. A signed out device, a blocked person and a removed right end at once.

Meanwhile build what needs no new piece of the platform.

## Step 2: encrypted chats in our page

Find out first, by trying it, and write down what you see:

- **Where the keys live.** An app's page and its surfaces may have no lasting storage of their own in the browser. If so, propose a general piece: a store on this device for this person and this app, closed to every other app and emptied when the person signs out. No way around the sandbox.
- **Size and speed.** The crypto part is an asset loaded only when somebody opens an encrypted chat. The page itself stays within its limit.

Then:

- A new chat between two people offers encryption; the lock is seen in the head of the chat. A chat that exists stays as it is until somebody turns it on. Whether new chats are encrypted by default is asked of the owner; build it as one switch of the administrator.
- More than one device, a new device that reads the old messages again with the recovery key, a lost device.
- Notices say who wrote, never what.
- Files are sealed in the browser before they are sent.

### Search

As Element does it on the desktop, but in the browser: the device opens the messages, builds a small index of words and keeps it sealed on the device.

- One list of results from server and device; nobody has to choose where to search.
- The index grows while the chat is used and in the background, newest first. As long as it is not complete, the search says how far back it reaches.
- If the browser has thrown the index away, it is built anew without a word being lost.
- Numbers wanted: 10,000 and 100,000 messages, time to build, time for a search, size on the device; also on a phone.
- For the search over everything (Ctrl+K) propose a general piece: an open page or a part of an app adds its own results on the device. Design only.
- The assistant does not read encrypted chats and says so when asked.

## Step 3: other servers

Only a design for now: joining and leaving rooms, checking what other servers send, retries, a list of allowed or blocked servers, spam and reports, what an administrator sees, and what it costs to run. It is large; a first version that allows only named servers may be enough. Compare a well-kept library with writing it ourselves.

## Done means

Two people with Element X, Element Web and our page in one room, on a wide screen and a phone, read, write, search and send files, and nothing is lost when one of them changes the device. Real programs, a real a.cloud, and an honest list of what was not tried.
