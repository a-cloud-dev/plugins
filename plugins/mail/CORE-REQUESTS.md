# Requests to the core

What the platform cannot do yet and this plugin needs, most costly first. Nothing of it is worked around. State: SDK 1dc74ef, a.cloud 6496f3cd.

**After the rule of 2026-12-23, 13:30** (only general pieces that a second app would use too):

- General: 1 (every form with a text), 3 (writing beside anything), 4 (calendar, chat), 6 (reminders of any app), 8, 9, 10, 12, and the speed in 7, which every app with search has.
- About the mail server of a.cloud, not logic of this app, but without a second app today: 2, 5, the headers in 11. The lead session decides whether they stay.
- Taken back, because only mail would use them: search operators and totals in the core (the plugin has its own), absence replies only to known people, a signature for each address in the core.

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

**A window that stays:** a message being written stays while the person looks something up in Files or the calendar; its text, its upload and the saving every 2 seconds go on; closing the tab asks when something is not saved. Webhooks: mail needs none.

## 1. Mod+Enter in the editor

- **What:** in `RichText`, Mod+Enter inserts a page break and never reaches a `Hotkey` of the page (`ui/RichText/engine/keymap.ts`). Mod+Shift+Enter is swallowed too.
- **What a person notices:** the most used key of a mail program does not send while the cursor is in the text. It works from every other field.
- **Wished:** `RichText` gives Mod+Enter to the page when the page has a hotkey for it.

## 2. A mail drawn as it was sent

- **What:** there is no safe way to show HTML of a stranger. Announced as coming.
- **What a person notices:** newsletters are shown as text with links, without layout and pictures.
- **Wished:** an element that takes the message and an attachment list, blocks remote pictures until allowed, and tells when a link was pressed.

## 3. Compose window

- **What:** `SidePanel` is the only place to write beside the list, and there is one.
- **What a person notices:** one message at a time; no small window at the edge, no full screen.
- **Wished:** a docked window that can be made small and large, more than one at a time.

## 4. Field for people

- **What:** `TextField` has no suggestions under the cursor and no chips.
- **What a person notices:** recipients are text. Enter takes the first suggestion; the arrow keys do not walk through them.
- **Wished:** `PeopleField` with chips, suggestions from the page, arrow keys, paste of several addresses. Calendar and chat need it too.

## 5. Rules of the mail server

- **What:** a rule has one condition and moves, marks or stars. No labels, no forwarding, no deleting, no several conditions, nothing for mail that is already there.
- **What a person notices:** filters with labels or several conditions run when the plugin is opened, not when the mail arrives, so a mail program on a phone sees the unsorted inbox until then.
- **Wished:** conditions with and, or, not; actions for keywords, junk, trash and forwarding; or an event with the message that lets a plugin act without the person.

## 6. Acting when nobody is there

- **What:** jobs have no person, so they cannot open a mailbox.
- **What a person notices:** a snoozed conversation returns with the next visit, not at the minute. The notification comes in time.
- **Wished:** a job that runs for a person who allowed it.

## 7. Search in the mail server

- **What:** the platform finds words in sender and subject. The text of a message, attachment names and operators are not covered, there are no totals, and a list cannot leave out a label. The first tab of the inbox therefore reads further pages until it is full.
- **What this costs:** the plugin keeps a second full text index of its own, filled page by page while a person uses it.
- **Speed:** `search::find` first reads the rights of every entry the person has (`readable_entries.sql`, 73 to 98 ms with 10,000 entries) and then joins all of them (`find_entries.sql`, 46 to 53 ms), also when the subject is named and only one row can match. Looking for the words first, or checking the named subject once, would bring a search below 100 ms.
- **Wished:** the speed above, and text of an entry in the search of the platform, for every app. Operators and totals stay in the plugin.

## 8. Hotkeys

- **What:** `Hotkey` takes letters, digits and `/ ? . ,`. `#`, `!`, `[`, `]`, `_`, `*` and capital letters are refused.
- **What a person notices:** delete, spam, read and unread have keys only while the list has the focus, not in an open conversation.

## 9. Navigation

- **What:** `NavItem` has no count, no place to drop something on, and no levels.
- **What a person notices:** the number of unread messages is part of the name, and mails cannot be dragged onto a label.

## 10. A message with an action

- **What:** `Toast` has only text in the pair we may take (SDK 1dc74ef, elements 0.34). The review names an action since 0.41; the undo moves there as soon as that pair is under News.
- **What a person notices:** undo stands in the bar above the list and is not read out by itself.
- **Wished:** `Toast` with one action and a time, announced to screen readers.

## 11. Smaller ones

- Icons: archive, reply, reply to all, forward, send, spam, arrows, refresh.
- `IconButton` that opens a `Popover`, or a `Popover` that a hotkey can open.
- `Avatar` in a `Row` beside a long `Stack` gets narrower than its picture at 375 px, so the picture touches the name.
- Printing one conversation without the navigation.
- The headers `List-Unsubscribe` and `List-Id`, so that unsubscribing works without looking for a link and mailing lists are known for certain.
- `recent_people` names everybody who ever wrote. Whether the person wrote to somebody has to be searched in the sent folder.
- Forwarding of all mail, somebody else reading a mailbox.
- Generated types: a struct with `#[serde(default)]` or an enum inside another struct becomes `unknown`.
- `Answer::file` shows nothing for a blob that is not kept, because the address answers 404. The test stand-in accepts it, so no test finds this.
- The local PostgreSQL of `acloud-plugin test` does not start as root, as in many containers.

## 12. For the look of a mail program

- **Frame of a conversation:** drawn in a surface of our own now (`letters`). A surface is at least 80 px high, so a line of 56 px has to be stretched. Wished: 32 px as the lowest height.
- **Signs:** `archive`, `arrow-left`, `chevron-left`, `chevron-right`, `chevron-down`, `reply`, `reply-all`, `forward`. Until then archive is the parcel in the bar, and the arrows are drawn in the line of the subject.
- **Bringing something into view:** a page cannot scroll to an element. An answer whose place was on the screen can still have "Send" below the window, measured at 780 px height. Wished: `scrollTo` for an element, or a row that stays at the lower edge.
- **Width:** a page does not know whether it is on a phone; ours learns it from a surface after the first drawing. Wished: `useNarrow()`.
- **Small formatting bar:** `RichText` with a choice of tools. For mail: bold, italic, underline, colour, lists, quote, link, remove formatting, on one line, best placed below the text.
- **Fields without a label above:** `TextField` with the name inside or at the left, still read out.
- **Attach as a sign:** `FileField` draws a label and a wide button. Its label is empty here, so the group has no name for screen readers. Wished: a form of `IconButton` that opens the file choice.
- **Pictures inside the text:** `Draft` has `content_id` for attachments, but hidden and without a method. Wished: `Draft::embed(&blob, "cid")`, and drafts that give the picture back when opened.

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
