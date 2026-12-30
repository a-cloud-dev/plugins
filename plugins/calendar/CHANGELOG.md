# Changes

## [3.10.0](https://github.com/a-cloud-dev/plugins/compare/calendar-v3.9.1...calendar-v3.10.0) (2026-12-28)


### Features

* a calendar is shared with the list of the kit ([1b8fb85](https://github.com/a-cloud-dev/plugins/commit/1b8fb858230091720879a2f8a7f70cb39f4b03c3))
* a changed meeting says how many guests it goes to, and colleagues' copies move at once ([521993d](https://github.com/a-cloud-dev/plugins/commit/521993ddace77bb77bd16864f11c3274634ec95e))
* a short form, the answer first, a question that names the change, and a deleted meeting is gone everywhere ([568791c](https://github.com/a-cloud-dev/plugins/commit/568791cb66d6c6b5765d0c450d983c73240279f3))
* **calendar:** a busy guest is answered with the next time for all, and the form finds a time itself ([7b28d59](https://github.com/a-cloud-dev/plugins/commit/7b28d595e23ee5b30155f7d7c3f9db7cdb833c15))


### Bug Fixes

* a guest is no stranger in the form of the own meeting ([244c4ee](https://github.com/a-cloud-dev/plugins/commit/244c4ee48f83104ea5abf6589f1378beb78c61c1))
* a meeting is not in its own way when a time is looked for, and busy and maybe busy have one shape ([7a390ba](https://github.com/a-cloud-dev/plugins/commit/7a390ba62f6dcd51fafe865eac10a2c086b51681))
* an answer to one date stays when another date changes ([e2ba128](https://github.com/a-cloud-dev/plugins/commit/e2ba1289032bdd5d1772ac3f6ef03e88df500b7a))
* **calendar:** an old export whose parts are gone no longer stops every new one ([310ac9b](https://github.com/a-cloud-dev/plugins/commit/310ac9b382aa206437f6b3a7fd0e0c6769bd6861))
* **calendar:** files of up to 16 MiB are imported and exported in parts, and a full calendar opens ([a85e748](https://github.com/a-cloud-dev/plugins/commit/a85e7480225e1cb063698690a7c50b2f5c9de3bb))
* **calendar:** the import says what a file needs and when it holds no events, the store hears of the next version ([c80459b](https://github.com/a-cloud-dev/plugins/commit/c80459bf279de1175aadaa0ee0b362c879ab03ff))
* **calendar:** the time the form offers is always the first in the list, one search for both ([4a5792e](https://github.com/a-cloud-dev/plugins/commit/4a5792ef9098e8fbbb95b2544e5109968f9f3c8b))
* **calendar:** two steps of one export at the same time follow each other, no piece is left behind ([99036ff](https://github.com/a-cloud-dev/plugins/commit/99036ff9a041b670e7b2abbb7fd06d7462a05ce4))
* **security:** free times never tell who else is invited ([8fd5253](https://github.com/a-cloud-dev/plugins/commit/8fd52532fd110bbb374da12b8e82d5890bdd5d77))

## [Unreleased]

- Other apps can begin an event or a task here, and a meeting can begin a mail or a message to all its guests.
- A calendar others use stays with them when its owner is gone for good, or goes to the person the administrator chose, private events included; what nobody else has goes with them. Private events of somebody gone stay hidden from those who keep a calendar, and it goes with its last share.
- Files on an event are linked from Files instead of copied. Uploads go into a folder of the person there, which is remembered; older copies can be saved to Files.
- The search of the cloud finds events and tasks and opens them. Only who may read one finds it: private events of a shared calendar are found by their owner alone, and what is deleted or no longer shared is gone.
- Tasks have lists of their own with a name, a colour and an order, subtasks and stars, on a page of their own and beside the calendar. They are ordered by dragging or with Shift and the arrow keys, move between lists, and finished ones are folded away. Phones and other programs see the same tasks, stars, order and subtasks over CalDAV.
- Files of up to 16 MiB are imported. The window tells how far it is, then how many events were added, changed and skipped, and why. An import can be stopped and gone on with by importing the file again; nothing is there twice.
- A large calendar is exported step by step, and the page tells how far it is.
- While a guest is busy, the form of an event names the next time that works for everyone, and one press takes it. "Find a time" opens from the form too, keeps title, guests and length, and comes back with the chosen time. The first time that suits everyone is always in that list, over lunch too.
- After a change to an event with guests, the message with Undo says to how many guests it goes. The copy in a colleague's calendar moves in the same moment.
- A deleted meeting disappears with the copies in the calendars of its guests, and the message with Undo says that they are told.
- A new event asks for title, time and guests. Place, repetition and calendar are shown when you typed them, and under "More options".
- An invitation asks "Going?" first, right below its time.
- Sharing a calendar looks and works as in the other apps: type a name, choose what the person may do, done. Every permission says what it allows, and access is removed in the same menu.
- An answer to one date of a series stays when another date is moved, renamed or deleted. Only a date with a new time is asked about again.
- A guest who may change an event sees the next time that works for everyone, and the organizer counts too.
- The question about a series names the event and what changes.
- A meeting no longer counts as taken when a better time is looked for it, neither for you nor for its guests. "Busy" and "Maybe busy" have one shape, and the colour says how sure it is.
- A file without events, or one that is no calendar, says so on import and what to choose instead.
- Subscribed calendars may have up to 8 MiB, with all their events. Before, it was 3 MiB and nothing after the first 5,000 events.
- The page opens with more than 18 calendars, and with very long descriptions and tasks. Where there are more tasks than fit, the first ones are shown.
- The whole page is drawn with the kit of a.cloud: the same fields, menus, windows and colours as every other app, in one page that opens at once. Entries are filled with their colour.
- An event is changed in a panel beside the calendar, on a phone over the whole height. The calendar stays usable meanwhile.
- A phone opens with three days. Day, week, month and schedule are one tap away, and the choice stays.
- A right click on an entry has its menu, with your answer to an invitation. A double click changes the event.
- The search looks while you type, and arrow down goes through what it finds. A link to a task opens the task.
- `e` changes the event that has the keyboard.
- An export and a file on an event are saved with one click. Should it take longer than a few seconds, a window has the file ready. When it fails, the page says so.
- The choice of a denser calendar is gone: the height of the hours does it.
- A calendar that somebody deletes while you open the page no longer takes the page with it.
- What is half written stays: a new event beside an open one no longer closes it, a new event that is put away can be opened again, and the name and the description of a task count from the first letter.
- An event can go to another calendar and to another time in one save, also one date of a series and also by a guest who may change the event for everyone. The question says when the whole series goes along.
- What is moved, made longer, created or deleted is said in words with its new time, also to a screen reader.
- Several changes of the same event can be undone one after the other. Only the last one could be undone before.
- A change does not jump back any more when the page was just reading the calendar.
- A reminder opens the call of the event with one click and says how many more there are.
- The colour of an event stands in its right-click menu, the colour of a calendar in the menu of the calendar. Every calendar an event can be copied to shows its colour.
- The search shows all it found while you type, each with its colour and its day. Before, what was found by other words than the title could be missing.
- Arrow keys, Home and End go through the search results, tasks and other lists. A panel that you open has the keyboard at once and gives it back when it closes.
- Needs an a.cloud of level 106.

## 3.9.1

- The search finds tasks by title and description.

## 3.9.0

- Tasks: a list beside the calendar, also with the key `q`. "Call the dentist tomorrow 9:00" is understood; a task with a date stands in the calendar too, is ticked there, and moved by hand or key. A repeating one goes on to its next date when it is done. A task with a time reminds.
- Tasks live in the calendars, so a phone that syncs tasks over CalDAV has the same ones. They come along when a file is taken in or out, and wait in the trash for 30 days.

## 3.8.1

- Another app can read, change and cancel only the meetings it planned itself: a.cloud now says who asks.
- Built with the kit 0.93.1; needs an a.cloud of level 93.

## 3.8.0

- Files on an event, from the device or from Files. Everybody here who sees the event opens them with one click; who sees only that somebody is busy does not learn of them. Guests outside this a.cloud do not get them.

## 3.7.0

- Holidays of 204 countries as a calendar of their own, for 36 of them by region and with the school holidays. They renew themselves and make nobody busy.
- Calendars from elsewhere by their web address, from Google and Outlook at once and from any server the administrator enters. They are read again every three hours and can only be read. If one cannot be read, its events stay, and the list says so.

## 3.6.0

- A trash: deleted events wait there for 30 days, also those deleted from a phone or by somebody who may change the calendar. Restoring brings them back with their guests and can be undone. One event or all can be deleted for good. Private events of others stay hidden there too.

## 3.5.0

- The search finds events by place, description and guests too, also single dates of a series, with several words in any order and without accents. The nearest events stand first, and a line shows the words that were found.

## 3.4.0

- An empty calendar says how to start and takes a file with the events of another calendar. The first calendar of a person is named in their language.
- Large files are imported again: 20,000 short events took the page down before, now they take 17 seconds. A part that is too much for the server is sent in halves.
- The page never asks more often than a.cloud allows, so many changes by others no longer stop it.
- The year opens with a thousand endless series too; it failed there before.
- Whoever is invited, by people here or from outside, is reminded as set in their own calendar. Whole days take the reminders for whole days; an invitation from outside rang at 23:30 the day before.
- An event one has declined no longer rings, also a single date of a series.
- Whoever is on the guest list writes a short message to the others: people here get a notice, guests from outside an email. It replaces the link to one's own mail program.
- One time is written the same way in the grid, in the card and in the fields.
- Leaving the calendar with an event, a message or settings half written asks first. The words were lost without a question before. What is being saved counts too, so an update of the app cuts no save off, and so do words that could not be saved, as long as "Open again" is offered.
- A calendar or an export that fails says so in plain words of the reader's language.
- A mail app can send the answer to an invitation itself, so answering works without a mail server set up in a.cloud.
- The day ahead for the start page: whole days stand on their own date and without a time, declined events are left out, and a changed date of a series has its own title.

## 3.3.0

- On wish invitations from people of this a.cloud outside of one's working hours are declined at once, with a message to the organizer. Whole days and series with a date that fits are asked as ever, and one can still say yes.

## 3.2.0

- The organizer can allow guests to change an event. They edit it, drag it to another time, change the guests, for one date, from one date on or for all, and Undo takes it back for everyone. The organizer hears who changed it.
- Today and the arrows stand on the left of the bar, beside the month.

## 3.1.0

- People on the same a.cloud invite and answer each other without a mail server, also under an address that the mail app gave them.
- The gear, the views and the calendars open without loading the page again, and Undo keeps what it knew.
- A guest can propose other days for an event that lasts whole days.

## 3.0.0

- One bar instead of two: Today, the arrows, the view, the month and one gear stand in the bar of a.cloud, and there is one button to create.
- A guest answers a series from one date on, and the earlier dates stay as they were.
- Guests added to a series, or taken out of it, are so on every date, also where somebody had answered that date alone.
- A guest can invite others, and the organizer hears of it. The organizer decides whether guests may do so, and whether they see each other.
- Guests are suggested from Contacts.
- An invitation to an address of the mail app can be answered, and the answer names the address that was invited.
- Choose for every calendar whether you hear of events others add, change or remove. A notice opens the event.
- A calendar shared with everyone is offered to all, and stands only in the list of whoever ticks it.
- On a phone a swipe goes to the next or the previous days, and the menu holds the views.
- A guest answers one date of a series, or proposes another time for it. The organizer sees it on that date, also when the answer comes from a phone.
- Another time that a guest proposes in another program, such as Google Calendar, stands beside the guest.
- Answers by email come through the mail app, or by importing the file of an answer.
- A calendar can be shared with everybody who can sign in, with one switch.
- Answers and changes between two a.clouds count even when their mails come from the address of the server: a secret in each invitation proves them.
- A guest can propose another time, and the organizer takes it with one click.
- Every mail about an event says in its first sentence who writes and why.
- A meeting written on a phone also invites guests from outside by email, and an answer given on a phone reaches an organizer outside.
- A note with an answer also reaches an organizer of the same a.cloud. No other guest reads it.
- Other apps can ask for the dates of a person, plan a meeting, read it as it stands now, change parts of it and call it off.
- An answer to an invitation from outside can carry a note, and the organizer sees it beside the guest.
- On a phone the card of an event stands at the lower edge with its answers in sight, and a new event is written above the keyboard.
- A mail app can show an invitation it received and answer it with yes, maybe or no; the event then stands in the calendar and follows what its organizer changes.
- Guests from outside are invited by email, hear of changes and are told when it is called off. Their answers stand at the event by themselves, and Undo calls the email back for half a minute.
- An event can be moved into a calendar somebody else has shared.
- Calendar is an app of its own: day, four days, week, month, year and agenda, with several calendars, sharing, invitations, search, undo and import and export.
