# Requests to the core

What the platform cannot do yet and this plugin needs, most costly first. Nothing of it is worked around. State: SDK 7a8ac1f, a.cloud 05876c23. Numbers stay as they were; what the pair of 2026-12-23, evening, brought is gone from the list (Mod+Enter, mails as they were sent, compose windows, people, signs as keys, counts) and the correction release (line breaks of mails, counts of any size).

Mail reads and writes its own storage now. Gone with the core's: 2, 5, 6, 13, 15 and 17.

## 20. A key to sign what leaves (DKIM)

- **Solved** by 327240cd: `#[worker]` delivers to other servers.
- **Open:** a private key that the app may use for signing but not read. Announced for the pair after the next; no table is built for it.
- **To your plan of 12:33** (`[signing.<name>]`, `secrets::public_key`, `secrets::sign`): one key for all domains is enough, each domain publishes the same record. It has to be RSA with 2048 bits, PKCS #1 v1.5 over SHA-256, because large receivers do not check Ed25519. The public key as DER (SubjectPublicKeyInfo) in base64 goes straight into `p=`. To change a key without losing mail on the way, two have to stand side by side for some days: two names in the manifest do that.
- **The same place for a password:** fetching mail from an account elsewhere needs its password again and again. It must lie where the app can use it to sign in but not read it, as the key. No table is built for it either.
- **What a person notices:** large receivers put unsigned mail into spam or refuse it.

## 33. Most queries of an opening ask the same three things again

- **Measured** on 327240cd with 50,000 mails (`SCORECARD.md`, "before the core gets faster"): the inbox takes 170 queries, 22 of them Mail's. 83 are `SELECT now() = statement_timestamp()`, 24 look up the grants of the component, 17 the schema of the app. A conversation of 200 mails: 340, of them 166, 58 and 27.
- **What:** within one call ask grants and schema once, and check a connection when it is taken, not before each use.
- **Also:** `me()` costs a query each time it is called. Mail asks once now; kept for the call, no app would have to watch it.
- **Smaller:** a drawing area over 4000 px stops the whole page ("This app page stopped") instead of being cut off at 4000.

## 32. Ten seconds until the first word

- **What happens:** a connection to a worker's port on which the other side says nothing for 10 seconds is closed by a.cloud (`first_data` in `crates/runtime/src/service/limits.rs`). Mail itself would wait 60. The documentation does not name the limit.
- **What a person notices:** a mail program that shows an unknown certificate and asks whether to trust it has lost its connection by the time the person has read the question. Seen while walking with real programs against a server with a certificate of its own.
- **Wished:** 60 seconds, or a value the plugin names, and a line in the documentation. RFC 5321 asks a mail server for five minutes.
- **My answer until then:** leave it. With a certificate the program knows, nobody meets it.

## 31. An address Mail gives is unknown to the others

- **Solved** by Calendar 1.5.0: Mail hands its addresses over with `reached_at` before it asks about an invitation. Walked with both apps on 5f1b2d60: an invitation to an address only Mail knows is answered and stands in the calendar.
- **Left for the core:** `mail::identities()` is empty for everybody while no outgoing mail server is set and the address is not confirmed, then Calendar refuses every answer, because it sends through the core.

## 29. Apps that hold each other up

Seen on 05876c23 while Mail and Contacts were installed side by side.

- **An app built on an older SDK stops every installation.** `collections` changed its shape, Contacts and Calendar of yesterday were still there, and Mail could not be installed: "cannot be prepared: acloud:platform/collections@1.0.0#all: signature differs from the platform", without a word which app is meant. Switching the old apps off did not help, only removing them did, which deletes their data. Wished: the refusal names the app, and an app that is switched off is left out.
- **An optional app that comes later is not found.** Contacts was installed after Mail: every call was refused with 403 until Mail was installed again with a change; switching it off and on was not enough.
- **Again on 0ed6eff9:** Contacts and Calendar of an older pair in the database, and the server loads no app at all, also not Mail, which fits: "the platform does not offer this interface: acloud:platform/mail".
- **Solved** by 0ed6eff9: a missing optional app answers `unavailable`.

- **On 5f1b2d60:** Mail, Contacts and Calendar of one pair run side by side, installed one after the other.

## 28. Ask another app for a person who is not there

- **What:** a step or a job may call an app the person has allowed (`contacts::known`) on behalf of that person, as `Notification::send` already names its receivers.
- **Why:** mail is sorted while it is delivered, and nobody is signed in then. Gmail keeps mail of people in your contacts in the first tab. Mail finds that out only when the person opens the page next, so a notice for such a mail is missing.
- **Mine meanwhile:** the page puts it right with the first look.

## 27. `search::find` reads every entry of the app before it looks for the words

- **Measured** on `8a917b54` with 29,000 entries of mail: one `search::find(words, Some(&subject), 50)` takes 780 to 1080 ms, for a person with six mails as well. All of it is `WITH held AS … wanted AS …` (`readable_of` in `capabilities/finding.rs`): it takes apart `about` of every entry of the app, of all people. It grows with the mail of everybody.
- **Again** with 73,255 mails on 327240cd: 954 ms, at worst 1860 ms; every other page of Mail stays under 200 ms at the median.
- **What:** when `about` is given, narrow `wanted` to that subject. The index is there already: `plugin_search_entries_subject (tenant, plugin_id, about->0->>'kind', about->0->>'id')`. Without `about`: look for the words first; `visible_entries` checks the hits afterwards anyhow.
- **Why not an own index:** an app cannot have one. Row rules put the tenant first, and `@>`, `ILIKE` and `@@` are not leakproof, so Postgres reads the whole table instead (tried: 121 ms at 50,000 mails, with a gin index beside it).
- **Mine meanwhile:** one lookup for all words together. On 327240cd with 50,280 mails a search takes 591 ms; 65 of them are Mail's queries.

## 26. A certificate for `acloud-plugin dev`

- The badge is mended, thank you. What is left: ports with encryption stay shut without `PLUGIN_TLS_CERT` and `PLUGIN_TLS_KEY`, and while the core has mail they need `MAIL_SMTP_PORT=0` and its four siblings. `acloud-plugin dev` could make a certificate by itself.

## 24. Reading what is there, on a connection

- **What:** `Connection` reads a line (as text, so bytes above 127 and a bare line feed are lost) or an exact number of bytes. SMTP and IMAP need "whatever has arrived". Mail asks `bytes(n)` once for halves of 64 KiB and takes what is ready (`src/wire/line.rs`); it works, but `bytes` does not end when the server is about to stop, so an idle mail program holds it for the ten seconds.
- **Wished:** `client.some(most)`: at least one byte, `None` before a stop. And bytes as input of a step without base64.

## 21. Pictures from the web

- **What:** `acloud::fetch` reaches only hosts named in `plugin.toml`; a picture in a mail may lie anywhere. A frame has no network, and should not have.
- **What a person notices:** newsletters without pictures; the page counts them and says why.
- **Wished:** `fetch::picture(address)`: public addresses only, no cookies, kinds of pictures only, 10 MB at most, kept for a day. The sender then sees the server and not the person. Feeds and link previews need the same.

## 22. More room for mail

- **What:** 1 GiB of data and 5 GiB of files kept for each plugin, all people together. A mailbox of ten years has 5 to 20 GB; Gmail gives 15 GB to each person.
- **Wished:** a limit the administrator sets for each app, counted for each person.

## 23. Who is an administrator

- **What:** `me()` does not say it, so the page for addresses and domains cannot be shown to the right person. Today the domains are a setting of the app, and nobody can give a second address.
- **Wished:** `me()?.is_administrator`, or a page of the app inside the administration.

## 18. Functions of Contacts and Calendar for Mail

The address books and the calendar leave the core. Mail asks the apps then, both declared as optional; without them it goes on with the people one has written with.

**Contacts** offers `find` and `known` since 2db1eec5, and Mail uses them.

**A missing app ends the whole request** with 403 on 73fdd82f, although the guide says the call answers that the plugin is not there; written down by Chat as its request 30. For Mail this is worse than for others: it asks while it sorts new mail, so without Contacts the inbox itself is refused as soon as a mail arrives. An app installed later is only found when Mail is installed again. Mail builds nothing around it.

**Calendar** offers `invitation` and `respond` since 866896fa, and Mail uses them. Mail hands over the text of the part `text/calendar`, or else of a file `application/ics` or `*.ics`, up to 128 KiB, and knows nothing of iCalendar.

**The core** names such a part without a name `attachment-1.calendar`, which no program opens. Wished: `invitation.ics`, and in general the usual ending of the kind instead of its second half.

## 0. What mail needs of the four general pieces

Asked on 2026-12-23, 16:45. Numbers are those of the mail server of a.cloud today (`crates/mail`), which would have to become possible in a plugin.

**A part that keeps running, with ports**

1. Ports: 25, 465, 587 and 143, 993, some with TLS from the start, some switched to TLS in the middle (STARTTLS), with a certificate the administrator gives; the address of the other side for SPF and blocking; 200 connections for receiving, 10 per address, IMAP open and idle up to 29 minutes, a message up to 50 MiB in pieces, never whole in memory.
2. Outwards: connections to port 25 of any server on the internet, and DNS with MX, TXT and PTR, not only A and AAAA; without these three there is no delivery, no SPF, no DKIM and no DMARC.
3. In between: `#[step]` for the person who signed in with an app password, many short ones in one connection; a wake-up from a page or another connection within a second, so that IDLE tells of new mail; a stop with 10 seconds to finish, because a message is confirmed only when it is stored.

**Servers an administrator enters**

1. One relay: name, port 465 or 587, user and password, reached by SMTP with TLS and not by HTTP.
2. The password goes only to this server, and the page of the administrator shows whether the last sign-in worked.
3. Later the same for a mailbox elsewhere that is fetched by IMAP; there each person enters their own server.

**A window that stays:** answered with `keep` on `DockWindow`, in use since 5aec211c. One wish left: the browser asks before every reload while a kept window is open, also when everything in it is saved; it should ask only for `unsaved`.

## 1. A key that belongs to one window

- **What:** `Hotkey` counts for the whole page. With two `DockWindow`s open, both ask for `mod+enter`, and the first one registered gets it, wherever the keyboard is.
- **What a person notices:** with several messages open, Ctrl+Enter does not send but says that "Send" in the right window is meant. Anything else could send the wrong message.
- **Letters:** a letter counts whenever the keyboard is not in a text. Tab after the subject goes to the tool bar of `RichText`, and whoever types on there archives and deletes mails. Mail registers no letters while a window is open; the list and the conversation still hear them when they have the keyboard.
- **Wished:** a `Hotkey` inside a `DockWindow` counts while the keyboard is in that window, a letter of the page never counts there, and Tab from the field before a `RichText` goes into the text (the tool bar with Shift+Tab or Alt+F10). Counted: from the subject into the text it is 11 times Tab, in Gmail once. It is the most used way of writing without a mouse and the one daily task where Mail needs more keys than Gmail.

## 14. Leaving a page with unsaved words

- **What:** only a `DockWindow` with `unsaved` holds a person back and keeps the plugin running. A page cannot: an answer below its message is lost when somebody types and goes to another app or reloads at once, without a question. Nothing on the page is told that it ends.
- **What Mail does until then:** saves 0.7 seconds after the last letter and at the latest every 2 seconds, so at most the last words are lost.
- **Wished:** `unsaved` on `Page`, with the same guard. General: every form.

## 30. An update while somebody pauses in writing

An update of the app renews the page as soon as nothing is `unsaved`. Mail saves 0.7 s after the last letter, so it can happen in any pause: the window comes back without the cursor, and what is typed next is lost (23 of 26 words, with and without `core-fix/unsaved`). Please let the update wait while the cursor is in a field of the app or of its windows. Written into the README of `core-fix/unsaved` too.

## 16. From the walk of 2026-12-24

- **Taken from the pair ee75d9e, thank you:** the one search field with people suggested while typing, line fields for "To" and "Subject", the round button on a phone.
- **`/` out of the list:** while the keyboard stands in a `Surface`, `/` does not reach the search in the bar (walked on 73fdd82f). The surface tells its page every key, but a page has nothing to lead into the field; it worked with the field of Mail's own. Wished: the shell hears `/` from a surface too, as it hears ⌘K, or `useSearchFocus()`.
- **The search field opens its entries late:** `BarField` shows them after the first letter or ↓, not when the cursor enters the empty field, so earlier searches stay unseen. And after a chosen entry the typed words stay in the field although `search.value` is empty. Wished: open on focus where there are `commands`, and empty the field once an entry is chosen.
- **`Select` as a line:** "From" still stands in a box above "To" and "Subject". Wished: `variant="line"` for `Select`.
- **The text fills the window:** `RichText` in a `DockWindow` is 96 px high at least and never grows into the free room. Wished: `fill`, or by itself where it stands in a `DockWindow`.
- **The foot of a window** takes `Button`s only. Send now stands in one line with later, files, more and the bin, so it scrolls with a long text. Wished: a `Row` at the end of a `DockWindow` stays at its foot, whatever is in it. Until then a long text pushes "Send" out of sight; `Ctrl+Enter` sends from anywhere.
- **A `List` in a `DockWindow` is cut off** when the window is full: its children stand in a `contents` element, so `[&>*]:shrink-0` never reaches them and a list of one file shrank from 52 to 31 px. Mail puts a `Stack` around it.
- **axe 4 on f8849ccf**, ten pages, 1440 light and 375 dark: the frame of a page has an `<html>` without `lang`; a `DockWindow` is a second `<header>` landmark without a name of its own; a `NavItem` with a count is called "Inbox, 97" while it shows "Inbox 97". What was Mail's own (pale initials, labels and "Being sent") is mended.
- **Somebody without an address:** Mail says so and where an administrator gives one. Wished: `me()` says whether the person administers this a.cloud, and a button may lead to `/admin/mail`; both are not possible today, so everybody reads the same words.
- **The absence reply has no name:** it arrives as "ben", from the address alone, while every other mail of the same person says "Ben Cole" (walked on 73fdd82f). Wished: the name of the identity in its `From`.
- **The same mail twice:** `Header` has no `message_id`. Mail finds the sent and the received copy of a mail to oneself by sender, subject, first words and time. Wished: `message_id` in `Header`.

## 7. Search

- **What:** the text of a message is not in the search of the platform; the plugin keeps a full text index of its own.
- **Speed:** `search::find` first reads the rights of every entry the person has (`readable_entries.sql`, 73 to 98 ms with 10,000 entries) and then joins all of them (`find_entries.sql`, 46 to 53 ms), also when the subject is named and only one row can match. Looking for the words first, or checking the named subject once, would bring a search below 100 ms.
- **It grows with the index:** with 20,000 entries of one person the reading of the rights alone takes 505 ms of the 650 ms of a word search (f8849ccf); the words themselves are found in 31 ms. This is the most costly line for a person with much mail.
- **Wished:** the speed above, and text of an entry in the search of the platform, for every app. Operators and totals stay in the plugin.

## 9. Navigation

- **What:** `NavItem` has no place to drop something on, and no levels.
- **What a person notices:** mails cannot be dragged onto a label.

## 10. A message with an action

- **What:** `Toast` with an action stays 8 seconds, fixed, and the same words twice in a row are shown once.
- **What a person notices:** calling back a sent message works for up to 30 seconds, but the button goes after 8. Mail keeps a second one above the list for that reason.
- **Covers a window:** at 768 px a toast lies on the foot of a `DockWindow` and covers "Send"; with the mouse on it, it stays.
- **Wished:** `seconds` on `Toast`, and its place above an open `DockWindow`.

## 11. Smaller ones

- Icons: archive, reply, reply to all, forward, send, spam, arrows, refresh.
- `IconButton` that opens a `Popover`, or a `Popover` that a hotkey can open.
- `Avatar` in a `Row` beside a long `Stack` gets narrower than its picture at 375 px, so the picture touches the name.
- Printing one conversation without the navigation.
- The headers `List-Unsubscribe` and `List-Id`, so that unsubscribing works without looking for a link and mailing lists are known for certain.
- `recent_people` names everybody who ever wrote. Whether the person wrote to somebody has to be searched in the sent folder.
- Somebody else reading a mailbox.
- Generated types: a struct with `#[serde(default)]` or an enum inside another struct becomes `unknown`.
- `Answer::file` shows nothing for a blob that is not kept, because the address answers 404. The test stand-in accepts it, so no test finds this.
- The local PostgreSQL of `acloud-plugin test` does not start as root, as in many containers.

## 12. For the look of a mail program

- **A surface is at least 80 px high.** A mail of one line leaves a hole of 60 px between its words and "Reply"; Gmail has none. Wished: 24 px.

- **Frame of a conversation:** drawn in a surface of our own now (`letters`). A surface is at least 80 px high, so a line of 56 px has to be stretched. Wished: 32 px as the lowest height.
- **Signs:** answered, `archive`, `reply`, `reply-all`, `forward`, `send` and `spam` are in use.
- **Bringing something into view:** a page cannot scroll to an element. An answer whose place was on the screen can still have "Send" below the window, measured at 780 px height. Wished: `scrollTo` for an element, or a row that stays at the lower edge.
- **Width:** answered, `useNarrow()` is in use.
- **Small formatting bar:** `RichText` with a choice of tools. For mail: bold, italic, underline, colour, lists, quote, link, remove formatting, on one line, best placed below the text.
- **Fields without a label above:** `TextField` with the name inside or at the left, still read out.
- **Attach as a sign:** `FileField` draws a label and a wide button. Its label is empty here, so the group has no name for screen readers. Wished: a form of `IconButton` that opens the file choice.
- **Pictures inside the text:** `Draft` has `content_id` for attachments, but hidden and without a method. Wished: `Draft::embed(&blob, "cid")`, and drafts that give the picture back when opened.
- **`MailBody` on a phone:** at 375 px in German the line about hidden pictures is wider than the screen, its second button is cut off (`pictures/newsletter-375-light.png`). Wished: the buttons below the text.
- **`Tabs` on a phone:** a page opened on a tab further right (`/settings?tab=absence`, also after a reload) shows the row from its start, the chosen tab is out of sight and nothing is marked. Wished: the chosen tab rolls into view.
- **Bars above a filled surface:** `<Page fill>` gives the list its exact height, but what stands above it (`Tabs`, `Row`) loses its margin: tried, "Select all" stands at 0 px on a phone. Without it the page scrolls 19 px beside the list, 83 px on a phone. Wished: a margin for everything on a filled page that is not a surface. Mail waits with `fill` for it.
- **`FileField` in a `Row`** stands 3 px lower than the buttons beside it.

## Things

Answer to the note of 2026-12-23, 12:00. Nothing of it is built as a bridge to a single app.

**Things of mail**

| Thing | What its card shows | Who may see it |
| --- | --- | --- |
| Conversation | subject, people, number of messages, first words of the newest, time, paperclip, labels | only the owner of the mailbox; everybody else sees "No access" |
| Message | sender with picture, time, first words | as above |
| Attachment | name, kind, size, small picture | as above; saved to Files it becomes a file with its own rights |

**Buttons mail wants to put on things of others**

- Person, contact: write a mail, show all mail with this person.
- File: send as an attachment.
- Event: write to everybody who is invited.
- Page, issue: send as a mail, with its card in the text.

**Slots mail offers**

| Name | About | Where | How large |
| --- | --- | --- | --- |
| `conversation.side` | the conversation: its people, subject and addresses | beside an open conversation, folded by default; below it on a phone | 320 px wide, up to the height of the window, several below each other |
| `conversation.actions` | the conversation | menu "More" of the conversation: make an issue, an event, a page of it | one line each |
| `message.found` | one message | below its text: an invitation answered, a parcel followed, a card for a link to a thing | full width, at most 240 px |
| `person.card` | an address | when pressing the name of a sender | 320 by 240 px |
| `compose.insert` | the draft | menu beside "Send": a free time, a file, a card of a thing | one line each; the answer is text, a file or a card |

**Slots mail wants to fill:** the newest unread mail on "Today" (up to five lines); mail with this person on a contact; mail about this event in the calendar.
