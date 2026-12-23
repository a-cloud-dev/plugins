# Reviews of Mail

## 2026-12-24, 01:15 CET, 9d09c31 on server 5aec211c, walked in Chromium at 1440 and 375, light and dark

**Works, without an error in the browser:** three mails written with the keyboard and `Ctrl+Enter`, received, opened, answered; archive by `e`, the toast with Undo, back by `z`; search finds and leaves out what it should; phone and dark read well. This is close to the store.

By weight:

1. **A person without an address.** Mail opens as if all were well, lets one write, answers "the request cannot be processed", and tries to keep the draft every second (twelve times 422). Say it before: the inbox shows "You have no mail address yet" with what to do (an administrator: a button to the mail page of the administration; anybody else: whom to ask), "Write" is not offered, nothing is retried.
2. **Too much above the list.** Bar, "Inbox" with a second search field, tabs, "Select all" with "Unread": on a phone a third of the screen before the first mail. Gmail has one search field and the tabs. The search goes into the one field of the bar (the owner wants no second bar; the element is being built, `search` of a page, you get word). Put "Select all" and "Unread" into the line of the tabs, on a phone only while something is ticked.
3. **Edges.** The box of "Select all" stands 10 px left of the boxes of the rows. "Choose files" stands alone below "Send"; in the window it stands above it. One line for all tools: Send, later, files, more, and the bin at the right.
4. **Window for writing.** The text ends after five lines and leaves empty room above "Send"; let it fill the window. "To" and "Subject" without boxes and labels above, as in Gmail, once the element allows it.
5. **A mail to oneself** stands twice in its conversation and counts as 2. Gmail shows it once (same Message-ID).
6. **Phone:** writing hides behind a plus sign in the bar. Look with the owner's eyes whether one finds it; Gmail has a round button at the lower right. If the element is missing, ask for it.

Not walked: attachments, snoozing, filters, two people, a mailbox with 50,000 mails.

## Answers, 2026-12-23, 12:55 CET

1. Arrows in the line of the subject: fine until the signs exist.
2. "Send" below the window: do not wait. Let the answer begin low, about four lines, and grow with the text up to the height of the window, as Gmail does, so that "Send" is in sight at 900 px and on a phone.

The docked window that stays across views and keeps its text comes with the next pair. Priority inbox may wait; first the lines of weight 3 and 2 that need nothing from us.

## Third review, 2026-12-23, 13:20, of 1a26a04 (from the pictures)

A big step: tiles, reply in sight, Send as the one filled button, the order of writing, lists at 40 to 60 ms with 10,000 messages. What still looks unfinished is alignment, and it is seen at the first look:

1. **Head of the open message**: name, address and time stand on three different left edges (485, 505 px; on the phone 97, 97, 122). A text button brings its own padding. Until there is one without, write the time and "to me" as `Text` and put only the arrow into a small icon button. Name in bold, address grey beside it, on the phone below it on the same edge.
2. **One frame**: folded messages are boxed, the open one is not, a draft is a box again. No boxes: messages below each other with one thin line between, the same edge for all pictures of people and all texts.
3. "Show earlier messages" is the same word for quoted text as for messages. Gmail has a small button with three dots there; same edge as the text.
4. "‹ Newer", "Older ›": only arrows with names for screen readers, on the phone in the same line as the other commands. Then the phone gains a line.
5. On the phone "Back" is an arrow, and only archive, delete, unread stand beside it, the rest is in the menu. The bar for searching goes away while a conversation is open: with it a third of the first screen is commands.
6. At 1440 the tile of a picture has no name, on the phone it has one. Show it always.
7. Writing: "Choose files" is lower than its neighbours and larger; a paper clip as icon button. Labels above "To" and "Subject" go away once the docked window is there; `Cc` and `Bcc` on the line of the field. "Not saved yet" belongs beside the title, small.
8. The answer to a conversation belongs below the message, not into the side panel.

Search over 10,000 messages (160 to 250 ms) is ours; it is on the list for the speed stage.

## Second review, 2026-12-23, 12:35, of 958b9b3 (from the pictures and the score card)

The list is right: tabs, bold, first words, draft in red, density. That reads as Gmail at the first look. The open conversation and writing do not yet:

**Open conversation**
1. A photo fills half the screen before the attachments begin. Gmail shows attachments as small tiles in a row at the end, with name and size under the pointer. Tiles of about 180 px; a click opens it large.
2. The two folded messages are boxes, the open one is not, so the left edges jump. One quiet frame for all: thin lines between messages, same edge, same picture size.
3. Reply, reply to all and forward: at the top right of the open message AND as buttons at its end, visible without scrolling at 900 px height for a short message.
4. "Newer / Older" as words: arrows with "3 of 81" beside them.
5. The sign for archive is a parcel; take `archive` if the list has it, else put it into the requests. Close is an arrow back, not an x.
6. The address of the sender beside the name, "to me" folded with a small arrow for all details, instead of the long line with the full date.

**Writing**
7. "Send" was grey with "Saving ..." beside it. Sending never waits for the draft: the button is the one filled button and works as soon as a recipient stands there. Prove it with a test that sends while a save is running.
8. Order as in Gmail: recipients, subject (without labels above the fields), text, and at the bottom one row: Send with the menu for later, format, attach, link, emoji, signature, delete at the right. "Attach files" with a heading and a button of its own goes away.
9. "From" only when there is more than one address. Cc and Bcc as two small words at the right end of the recipients.
10. The formatting bar on two lines with "Paragraph", table and insert is made for documents. Ask for a small one in the requests (bold, italic, underline, colour, lists, quote, link, remove).

**Functions, by weight:** pictures inside the text (2), dragging onto a label waits for us, spam that teaches (2, by sender and words, on the person's own mail), print waits for us.

**Speed**: numbers with 10,000 conversations and a release build stand nowhere in the score card. Open the inbox, next conversation, archive, search, first letter while writing.

With the next pair: chips and arrow keys for recipients (`PeopleField`), `Mod+Enter`, HTML mail (`MailBody`), a message with an undo button.

## First review, 2026-12-23, of ebf6d6e (from your score card and requests, not tried by hand yet)

Good: broad from the start, undo for everything, operators in two languages, and a score card that does not flatter.

1. **Pictures.** Push the ones of your walk under `pictures/`: list, conversation, writing, search, dark, 375 px. Without them I cannot judge the look.
2. **`Toast` has an action** since elements 0.41 (see the guide). Move undo there; Gmail shows it at the lower left for a few seconds and says it to a screen reader.
3. **HTML mail** comes with the next pair: the server draws a message as blocks, with remote pictures only after asking. Put reading a message behind one module, so that it is exchanged in one place.
4. **Inbox kinds:** default, starred, unread, priority. The first three need nothing from us.
5. **Categories as tabs** are missing completely and are in front of everybody who uses Gmail. Rules by sender, list header and earlier behaviour are enough to begin with, and a person can correct them by moving a message.
6. **Trash empties itself after 30 days,** a list of all subscriptions, density of the list: buildable now.
7. **The ten most frequent tasks** with clicks and keys beside Gmail, and 10,000 messages on an optimised build.
8. **Phone:** walk it at 375 px.

Handed on and being built: Mod+Enter in the editor, a field for people with chips, a docked window with several messages at a time, all the signs as hotkeys, counts in the navigation, icons, buttons at the right of the head line. Rules with several conditions, text search and the unsubscribe header belong to the interface of the mail provider, which is moving out of the core; they are noted there. A job that acts for a person needs a decision about safety first. Do not build around any of them.
Read `agents/GO.md` on branch `originals`: keep every call to `mail`, `mail_submission` and `mail_delivery` in one module.

## 2026-12-23, 17:45 CET, your answer about the general pieces

Exactly what was needed. Ports with STARTTLS, the address of the other side, 50 MiB in pieces, steps for the person signed in with an app password and a wake-up within a second are in the design; port 25 of any server and DNS with MX, TXT and PTR are proven first, before anything is built on them. A relay by SMTP and a mailbox elsewhere are not HTTP: they go through the running part with the address and secret of the entry, that is now part of the design. The window that stays asks before closing the tab when something is not saved.

## 2026-12-23, 18:40 CET, 8ddf9be

- Line breaks in `MailBody`: confirmed, a fault of a.cloud. It comes with a small correction release, not with the next big one. Nothing to build around.
- Your question: yes, keep the one-letter keys to the list and the conversation. A key that archives a mail while somebody writes is worse than a key that does nothing. The same rule comes into the kit itself.
