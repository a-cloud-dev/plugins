# Requests to the core

What the platform cannot do yet and this plugin needs, most costly first. Nothing of it is worked around. State: SDK ee75d9e, a.cloud 73fdd82f. Numbers stay as they were; what the pair of 2026-12-23, evening, brought is gone from the list (Mod+Enter, mails as they were sent, compose windows, people, signs as keys, counts) and the correction release (line breaks of mails, counts of any size).

**After the rule of 2026-12-23, 13:30** (only general pieces that a second app would use too):

- General: 1, 6 (reminders of any app), 9, 10, 12, 13, and the speed in 7, which every app with search has.
- About the mail server of a.cloud, not logic of this app, but without a second app today: 2, 5, the headers in 11. The lead session decides whether they stay.
- Taken back, because only mail would use them: search operators and totals in the core (the plugin has its own), absence replies only to known people, a signature for each address in the core.

## 17. First of all: a starred mail one has answered is gone from "Starred"

- **What happens:** Ben stars a mail from Ada and answers it. "Starred" is empty then (walked on f8849ccf; the star itself is kept). The same holds for the list of a label and for `is:starred`, `is:unread` and `label:` in the search, whenever the newest message lies in another folder, above all in Sent.
- **Why:** `mail_threads_everywhere.sql` keeps one folder of each conversation, the one with the newest message, and then asks only this folder for the star, for unread and for the label.
- **Wished**, tried with 50,000 messages (starred 5 → 13 ms, label 13 → 17 ms, unread 1 → 6 ms, all mail unchanged):

```sql
    AND ($7 = '' OR EXISTS (SELECT 1 FROM mail_messages t
        JOIN mail_mailbox_messages l ON l.message_id = t.id
        WHERE t.thread_id = h.thread_id AND l.keywords @> ARRAY[$7]))
    AND (NOT $8 OR EXISTS (SELECT 1 FROM mail_heads s WHERE s.thread_id = h.thread_id
        AND s.messages > 0 AND s.unread > 0 AND s.mailbox_id NOT IN (SELECT b.id FROM mail_mailboxes b
            WHERE b.user_id = $1 AND b.role IN ('junk', 'trash'))))
    AND (NOT $9 OR EXISTS (SELECT 1 FROM mail_heads s WHERE s.thread_id = h.thread_id
        AND s.messages > 0 AND s.is_starred AND s.mailbox_id NOT IN (SELECT b.id FROM mail_mailboxes b
            WHERE b.user_id = $1 AND b.role IN ('junk', 'trash'))))
```

- **Until then** Mail does nothing about it. Reading folder by folder and merging would be a detour.

## 18. Functions of Contacts and Calendar for Mail

The address books and the calendar leave the core. Mail asks the apps then, both declared as optional; without them it goes on with the people one has written with.

**Contacts**, whose `src/api.rs` offers only `birthdays` today. Mail reads address books in one file, `src/contacts.rs`, for two things:

| Function | Given | Answer | What a person notices without it |
| --- | --- | --- | --- |
| `find` | words, how many | name and mail address, one line for each address, best first, from own and shared books; under 50 ms, it is asked while typing | somebody in the address book one never wrote to is not suggested in "To" and in the search |
| `known` | up to 50 addresses | those that stand in a book | mail of such a person lands in "Promotions" or counts as strange when spam is judged |

**Calendar**, which now writes invitations itself. Gmail shows them on top of the mail with the time, the place and "Yes", "Maybe", "No":

| Function | Given | Answer |
| --- | --- | --- |
| `invitation` | the text of the `.ics` of a mail | title, start, end, whole day, place, who invites, my answer so far, whether it was called off or is out of date; nothing when it is none |
| `respond` | the same text, the answer | nothing; the event stands in the calendar and the one who invites is told |

Mail hands over the text of the attachment and knows nothing of iCalendar. That text is the part `text/calendar`, or else a file `application/ics` or `*.ics`.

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

## 15. Files of a draft in the mail stand-in

- **What:** `mail::messages` of the stand-in lists no `parts` for a message saved or sent with files, neither attached nor taken from another one; the server does. A test that opens a draft with a file has to add it by hand with `add_mail_attachment`.
- **Wished:** the stand-in lists them as the server does.
- **Also:** a mail to one's own address arrives in the conversation it was sent from, as on the server; in the stand-in it never arrives, so this is proven by unit tests and a walk only.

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

## 2. The text of a mail

- **Lost on the way:** `Draft::document` drops the font, the size and `code`, which `RichText` offers. A person sees them while writing, the receiver does not.
- **The line above a quote** is always `Name <address>, 2026-12-23 10:00 UTC:`. Wished: the language and the zone of the person ("On Tue, 23 Dec at 11:00, Lena Park wrote:"). `MailBody` folds the quote but leaves this line standing above "Show quoted text"; it belongs into the fold.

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
- **It grows with the index:** with 20,000 entries of one person the reading of the rights alone takes 505 ms of the 650 ms of a word search (f8849ccf); the words themselves are found in 31 ms. This is the most costly line for a person with much mail.
- **With 50,000 messages** a list of a rare or empty label takes too long (`mail_threads_in_mailbox.sql`, 90 ms for a label nobody carries): it walks the whole mailbox and looks for the label at every conversation. Asked the other way round, `thread_id IN (SELECT t.thread_id FROM mail_mailbox_messages l JOIN mail_messages t ... WHERE l.mailbox_id = $2 AND l.keywords @> ARRAY[$7])`, the same rows came in 7 ms; with 800 labelled messages both take 12 to 14 ms. The names of all labels (`unnest(x.keywords)`) cost another 18 to 23 ms on every page.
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
- Forwarding of all mail, somebody else reading a mailbox.
- Generated types: a struct with `#[serde(default)]` or an enum inside another struct becomes `unknown`.
- `Answer::file` shows nothing for a blob that is not kept, because the address answers 404. The test stand-in accepts it, so no test finds this.
- The local PostgreSQL of `acloud-plugin test` does not start as root, as in many containers.

## 12. For the look of a mail program

- **Frame of a conversation:** drawn in a surface of our own now (`letters`). A surface is at least 80 px high, so a line of 56 px has to be stretched. Wished: 32 px as the lowest height.
- **Signs:** answered, `archive`, `reply`, `reply-all`, `forward`, `send` and `spam` are in use.
- **Bringing something into view:** a page cannot scroll to an element. An answer whose place was on the screen can still have "Send" below the window, measured at 780 px height. Wished: `scrollTo` for an element, or a row that stays at the lower edge.
- **Width:** answered, `useNarrow()` is in use.
- **Small formatting bar:** `RichText` with a choice of tools. For mail: bold, italic, underline, colour, lists, quote, link, remove formatting, on one line, best placed below the text.
- **Fields without a label above:** `TextField` with the name inside or at the left, still read out.
- **Attach as a sign:** `FileField` draws a label and a wide button. Its label is empty here, so the group has no name for screen readers. Wished: a form of `IconButton` that opens the file choice.
- **Pictures inside the text:** `Draft` has `content_id` for attachments, but hidden and without a method. Wished: `Draft::embed(&blob, "cid")`, and drafts that give the picture back when opened.
- **`MailBody` on a phone:** at 375 px in German the line about hidden pictures is wider than the screen, its second button is cut off (`pictures/newsletter-375-light.png`). Wished: the buttons below the text.
- **Bars above a filled surface:** `<Page fill>` gives the list its exact height, but what stands above it (`Tabs`, `Row`) loses its margin: tried, "Select all" stands at 0 px on a phone. Without it the page scrolls 19 px beside the list, 83 px on a phone. Wished: a margin for everything on a filled page that is not a surface. Mail waits with `fill` for it.
- **`FileField` in a `Row`** stands 3 px lower than the buttons beside it.

## 13. The test kit and attachments

- **What:** in the test kit a blob from `mail::attachment` cannot be kept ("the content of a file or message is not yours to keep"). The server (`crates/core/src/capabilities/mail/content.rs`, `as_blob`) stores it as an own blob, which can be kept.
- **What it costs:** mail copies each attachment into a blob of its own before showing it, so that both agree.
- **Wished:** one answer for both, or a way to show an attachment on a page without keeping it.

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
