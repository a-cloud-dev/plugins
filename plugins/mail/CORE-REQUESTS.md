# Requests to the core

What the platform cannot do yet and this plugin needs, most costly first. Nothing of it is worked around. State: SDK 1dc74ef, a.cloud 6496f3cd.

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
- **Wished:** text search with the operators of `src/search/parse.rs`, and a total.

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
- Forwarding of all mail, somebody else reading a mailbox, absence replies only to people one knows.
- An own name and signature for each address.
- Generated types: a struct with `#[serde(default)]` or an enum inside another struct becomes `unknown`.
- `Answer::file` shows nothing for a blob that is not kept, because the address answers 404. The test stand-in accepts it, so no test finds this.
- The local PostgreSQL of `acloud-plugin test` does not start as root, as in many containers.
