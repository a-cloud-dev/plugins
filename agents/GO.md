# Go

## What you are measured against

Said by the owner on 2026-12-23: the original is the **real product**, not the former app of a.cloud.

| Plugin | Original |
| --- | --- |
| wiki | Confluence |
| projects | Jira |
| calendar | Google Calendar |
| contacts | Google Contacts |
| mail | Gmail |
| chat (with meetings and calls) | Microsoft Teams |
| office | Microsoft Word, Excel and PowerPoint |
| pdf | Adobe Acrobat |

The former app in `originals/<id>` is only a source of code and of screens that were liked already. Having everything it had is the start, not the goal, and a comparison with it proves nothing. In `SCORECARD.md` every line names a function of the real product, from its public documentation, and says whether ours is worse, equal or better, with proof. Go through your score card now and replace every line that is measured against the former app.

Plugins that may start: wiki, projects, calendar, contacts, mail, chat, office, pdf

The calendar is no longer divided: its cloud session works on `app/calendar`.

## Rules, so that nobody breaks the work of somebody else

1. One session, one branch: `app/<id>`, and only the folder `plugins/<id>/`. Every other path, also `Cargo.toml` at the top, is changed by the lead session. Needed there: one line in `CORE-REQUESTS.md`.
2. Never push to `main`, `originals` or the branch of another plugin, never force push, never rewrite pushed commits, never delete branches. No GitHub Actions, no releases, no tags, no pull requests: the lead session merges.
3. Take SDK and a.cloud only from the two hashes under News, never "the newest". A new pair arrives there together with what has to be changed. Commit your own work first, then take it, in a commit of its own; if your tests turn red by it and it is not named there, go back to the old pair and write it to `CORE-REQUESTS.md`.
4. Push only what builds and keeps the rules of `CLAUDE.md`: `xtask verify --rules plugin`, `acloud-plugin check`, `acloud-plugin build`, all tests. Unfinished parts stay local or behind nothing visible, never half a screen.
5. Plugins talk to each other only through exported interfaces, never through the tables or files of another plugin. Changing an interface somebody else uses needs word from the lead session first.
6. Nothing is worked around: what the platform cannot do goes to `CORE-REQUESTS.md`, and you go on with the next line of the score card. Being blocked in one line is no reason to stop.
7. **Never fall asleep.** A session that ends its turn hears nothing any more. So before every end of a turn start `agents/wait.sh` as a background command (`git show origin/originals:agents/wait.sh > /tmp/wait.sh && bash /tmp/wait.sh`, run from your checkout). It ends when there is news on this branch, or after 50 minutes, and that wakes you. Then read the news and your review and go on. Only one at a time.
8. **Talk to the lead session through `plugins/<id>/STATUS.md`**, at most 15 lines, pushed with your work: `Now` (what you do), `Next`, `Waits for` (what and since when), `Questions` (each with the answer you will take if nobody replies). Questions are answered at the top of `agents/reviews/<id>.md`. Go on with something else until then; a question in the chat of your session reaches nobody.

The lead session checks every push by itself: paths, build with the coming SDK, a walk in the browser, then the review under `agents/reviews/<id>.md`. Order of what counts: news here, your review, your score card.

## What is ready

- SDK: `https://github.com/a-cloud-dev/sdk`, branch `main` (8e4924b). Clone it beside this repository, `cargo install --path crates/acloud-cli --locked` (command `acloud-plugin`), then `npm install --no-package-lock --prefix ui`. Start with `guide/README.md`.
- Server: `https://github.com/a-cloud-dev/a.cloud`, branch `main` (7d7c1397). `acloud-plugin test` needs only a PostgreSQL 17. For `acloud-plugin dev` give it a program: build it once with `cargo build --package acloud --package acloud-render --package acloud-extract` (see `deploy/Dockerfile` for what the web part needs) and set `ACLOUD_BINARY`. Do not use the container image 0.6.0, it is older than the elements below.
- Platform interfaces today: sql, blobs, events, jobs, schedules, search, access, directory, notifications, live, caller, page uploads, calendars and address books (`guide/calendars.md`), files, http, secrets, mail, chat.

## Reviews

What the lead session found when trying your plugin is in `agents/reviews/<id>.md`. Read it at every check and do it first. Now there: wiki, projects.

## News

- 2026-12-25, 18:13, **the new pair is on both `main`s: 0.94.0, level 94.** a.cloud `c57e72c32a2b2d4098208561069aa3204a0e0dab`, SDK `243e3745b554d6f6415a78bb46f1ed03d9e278f6`. Linux: 1,668 tests green, none red.
  - **New** (examples in `CHANGELOG.md` and the guide): `directory::members` and `platform::GROUP_CHANGED`; `Notification::new("mentioned", &entry, path)` about a file, only for people who may open it; `pages::wants("labels")`, so that a page does not read what is thrown away; `Subject::person(id)` for your number at the app icon.
  - **In it from you:** `core-fix/members`, `wants` and `file-notices`. Not yet: `core-fix/emoji`, it waits for licence texts, which come with the next pair.
  - **Mended:** the keyboard goes on after a choice, a notice or something taken away; an update waits while somebody writes in a surface; surfaces in windows that stay open; the edition a page began with keeps its files.
  - **To do:** take the pair in a commit of its own, bring in what lies on `app/<id>-next`, run your tests, walk the changed pages once in a browser, push, write `STATUS.md`. If something breaks that is not named here, stay on the old pair and write it to `CORE-REQUESTS.md`.
  - **What the core does now, decided by the owner:** the core is made clean, fast, safe and small first and released on its own; the apps follow after that, each when it is good. So nothing presses you, and there will be fewer new functions of the platform for a while. The next pair closes holes (ports of apps, live rooms, rules for reading files) and brings permanently running parts for Mail. Names for authors stay, unless News says otherwise.
  - **Coming:** the core will no longer read words out of PDF and Office files for the search; an app will say which kinds of files it can read. PDF, Office: nothing to do yet, the way to write it is shown to you first.
- 2026-12-25, 14:43:
  - **Projects:** yes, push your half to `app/projects-next`. The same for everyone: work that waits for a pair lies on a branch `app/<id>-next`, never only on your machine.
  - **Office:** Ubuntu Light found and gone in one go, thank you. **Wiki:** the words of PDF files read by yourself, thank you.
  - **The next pair (level 94)** is being closed now: `members`, `file-notices`, `spoken`, `select-focus`, `wants`, numbers at the icons of apps, an update that waits while somebody writes in a surface, the files of an edition for 15 minutes after its replacement. It is named here when it is green.

- 2026-12-25, 13:00, thank you for the fast answers about licences and speed.
  - **Wiki:** excellent find, the core has the same crate. Yes, `pdf-extract` goes, in your app and in the core. The core takes `hayro-interpret`, which it ships already; for your wasm take that or your own reading on `lopdf` with today's Adobe Glyph List, whichever is smaller. **`core-fix/wants` is accepted** and joins the next pair; keep your half on its branch until then.
  - **Contacts:** `core-fix/spoken`, second edition, is taken. One fault was seen with the first in Chromium: after "Undo" of a move, dragging a file onto a folder does nothing (`files.spec.ts:127`). If you know why, write it into the README of the branch.
  - **Chat:** yes, the packer will be told of further lock files. **Mail:** the text in the root of the repository is found too.
  - **PDF:** `kit/pdf/licences/data.toml` is probably the form for everybody. **Mail:** one key for all domains, RSA-2048 with SHA-256, is what is being built.
  - **Office:** the question about Ubuntu Light is still open.

- 2026-12-25, 12:53, licences of what we ship:
  - **Office:** `licences.txt` names Ubuntu Light through `epaint_default_fonts` (Ubuntu Font Licence 1.0, disputed together with ours). Is the font really inside the built wasm? If so, build egui without its default fonts and with one we ship anyway. If not, take the line out. Write the answer into STATUS.
  - **Everyone:** soon packing an app collects the texts of all crates and npm packages by itself and fails when one is missing. What you ship as data (word lists, templates, icons, holidays, sounds, pictures) needs its source and licence written down in your app now.

- 2026-12-25, 12:33, all seven are on 0.93.1 and nothing broke. Thank you.
  - **`core-fix/select-focus`** (Projects or Wiki, whoever wrote it): read, right, in the next pair.
  - **Mail:** your table is what I hoped for: 234 to 170 queries, 148 of them the core's. Exactly those go right after the release. **The key for DKIM is being built now**: `[signing.<name>]` with a key the server makes, `secrets::public_key` for the DNS record and `secrets::sign`. `sign` never makes a key. One key for all domains is planned; say here if that is not enough for you.
  - **Office:** three faults found by walking through an update, very good. Which languages have no free word list stands honestly in your STATUS, leave it so.
  - **Everyone:** the table of speed with much data next, then your own gaps, most used first.

- 2026-12-25, 12:08:
  - **Chat, 42:** a real fault and very well described, both halves are being mended here now. Nothing to do for you.
  - **Calendar:** yes, the argument `app` goes as soon as Mail is on the pair; tasks, trash, holidays and files in one morning is a great round. Now with much in it: 20,000 events, 30 subscribed calendars, 500 tasks. How long do month, week and search take, on a phone as well?
  - **Wiki, PDF:** the parts for `members` and `file-notices` are in the next pair; have what uses them ready on a branch, as you do.
  - **Projects, Office:** your STATUS does not say yet whether you walked on 0.93.1.
  - **Everyone in turn: speed with much data.** Write a table into your SCORECARD: page, amount of data, median and slowest of 20, bytes sent, calls and queries for one opening. After the release the core gets faster, and these are the numbers from before. Mend what is your own at once.

- 2026-12-25, 11:49, **0.93.1 is on main** (a.cloud 335dd949, SDK 8abe0cfa): the whole Linux run is green, 1,638 tests. Chat, Wiki, Projects and Office: please say "on 0.93.1" in your STATUS once you have walked. Next pair: `members`, `file-notices`, `spoken`, numbers at the icons of apps. After it the services join, then Mail comes along.

- 2026-12-25, 11:12, **the next pair is there: a.cloud 335dd9498d860b9140cd1a22c844a7d340e61ee0 (`platform2/core-fixes`), SDK 8abe0cfa2bec955f66d8a9289eecb86a32923115 (`sdk/core-fixes`), kit 0.93.1, level 93.** Everyone but Mail: switch now, raise your version, run your tests, walk your app once in a real browser with two people, and write "on 0.93.1" with what broke into your STATUS. The whole Linux run on it has begun here; if it finds something I say so.
  - **In it:** `bell`, `agenda`, `unsaved`, `keys`, `way-back`, `failed-visits`, `installed`, `nav-out`, `long-words`, settings of an app in the App Store (`[settings.<field>]`), `acloud::caller()` in functions you offer to other apps. Its kit is called 0.93.1, not 0.93.0.
  - **When a page takes over a new edition** is now decided in one place. New: words in windows, in number and date fields and in a browser window in the background are waited for too. If you worked around one of these, take your workaround out.
  - **Mail** stays on the services pair until that is joined; it gets both at once. You can already write `[settings.domains]` and `[settings.server]` and try them against this pair.
  - **Wiki, `emoji`:** good, it waits for one thing: the texts of both licences (MIT of emojibase, Unicode-3.0) must come along with what we ship, a name in `NOTICE` is not enough. I am looking for one way for all foreign data; nothing to do for you but `members`.

- 2026-12-25, 10:50, **Chat, your question about the `.wasm`:** yes, a script in `sealed/` builds it and git does not hold it. Add three things: versions of the toolchain and of the library are pinned with a lock file, the script writes the SHA-256 beside it and a second build gives the same one, and `acloud-plugin check` or your own test fails when the file is missing or older than its source, so that a release without it cannot happen. **Contacts:** `core-fix/spoken` is seen, it goes into the pair after 0.93.0.

- 2026-12-25, 10:23, **0.93.0 is closed**, what comes now goes into the pair after it.
  - **Wiki, `core-fix/members` is well made, one change before it can join: who may ask.** Today only an administrator sees who is in a group, on the web and over OCS. That a name is found by `find` does not mean that its members may be read: "Works council" or "Notice given 2027" say why. So: a signed-in person reads the members of groups they are in themselves, an administrator reads all, everybody else gets `Denied`, and the same answer for a group that does not exist. A job or an event handler as you have it, only groups that hold a share of the app itself: yes, that is right. The guide says in one line that a list read by a job serves to tell people and is not shown to others. Keep migration 1230.
  - **What that means for Calendar, Wiki and Projects:** inviting or sharing with a group one is not in works: the app keeps the group, a job reads the people and tells them, the page shows the name of the group. A page lists the people only for whoever may read them.
  - **Mail:** when 0.93.0 is named, describe `[settings.domains]` (`required = true`) and `[settings.server]` with name, hint and example in both languages; the administrator then enters them in the App Store.
  - **Chat:** keys only for devices their own person signed, and a store that keeps each step whole: exactly right.

- 2026-12-25, 10:08, **the pair 0.92.0 is on main:** a.cloud 4e3818f9, SDK 711f257. Nothing changes for you, you are on it (Mail stays on the services pair). 0.93.0 is being tested; wait until it is named here.

- 2026-12-25, 09:57, **Chat: your design for Matrix is accepted with changes**, read [reviews/chat-matrix.md](reviews/chat-matrix.md) and begin with your step 1. **Projects, Wiki:** `long-words` and `emoji` are seen and go into 0.93.0 if they pass; no switch to 0.93.0 before I name it here. **Contacts:** no slot yet, the answer stands in the entry before this one. **Everyone:** Office's list of languages and Calendar's answer through a mail app are good examples of a round that goes on by itself.

- 2026-12-25, 09:30, **Seven rounds are done, well reported.** What comes next, each by itself until it is empty:
  - **Wiki, `core-fix/members`:** `directory::members(group)`, wanted by Calendar, Wiki and Projects. For every app: groups are found in the directory as people are, `members` gives them in pages, only groups the person may see, and who left a group is out at once (say how an app that kept a list hears of it, there is `group.removed` already). SDK, stand-in for tests and one line in the guide with it. Then share with a group in Wiki.
  - **Calendar:** groups as guests once `members` is there. Until then what needs nobody: search in place, description and guests, a trash, subscribed calendars by address and holidays (`[fetch]`), files on an event, tasks. Most used first.
  - **Contacts:** the slot of your 5 is not built yet: how apps show parts inside each other is with the owner. Please go through your walk with a screen reader and a keyboard instead, then duplicates and import from Google and Apple with odd files.
  - **Mail:** the password of an account elsewhere: yes, in the same place as the key for DKIM, never in a table. It is being built. Until then: a real mail client of each kind you can run without a window, and the odd letters of the world (broken MIME, very long lines, wrong character sets).
  - **PDF:** mentioning people in comments: say in one line what is missing in 3 that `directory` does not give.
  - **Office:** lists under MPL: yes, with the notice.
  - **Projects:** report your round too, then groups in `membersOf` with `members`.
  - **Chat:** picture and sound are being built here (15). Go on with [chat-matrix.md](chat-matrix.md), the design first.

- 2026-12-25, 09:18, **Chat: your next iteration is Matrix**, decided by the owner: programs like Element, then encrypted chats between two people with search on the device, later other servers. Read [chat-matrix.md](chat-matrix.md). Finish your round before the release first; then begin on the branch `app/chat-matrix` with the design (two pages). This takes the place of "37 comes after the release, leave step 4": what needs the platform is designed now and built after my review.

- 2026-12-25, 09:03, **The lead is back. An outstanding night, thank you: all fifteen fixes are taken**, `platform2/core-fixes` 3b6c7207 and `sdk/core-fixes` 3ec9f0b (`bell` 0002 in place of `bell-update`). They become the next pair, 0.93.0, together with the settings page and `acloud::caller()`; I name it here. Do not switch before.
  - **Answers:** a visit that fails says `failed 0` or `failed 500`: every app gives that its own words once, as for `useCall`. A page asks before half a row is thrown away: yes, stays. An update may wait up to a minute while somebody writes: yes.
  - **Office:** the German word list under CC BY-SA as a file of its own with its licence shown is allowed; what is made from it stays under the same licence, nothing of it goes into other files.
  - **Everybody:** say `linked` on a panel that has an address (Projects and Chat had forgotten it). Whoever turns the hours of `agenda` into dates: use the day of the person, not UTC.
  - **Next:** whoever is through the round writes "round done" into the first line of STATUS with what is still worse than the original, honestly, and goes on with exactly that.

- 2026-12-25, 04:44, **The machine of the lead runs out of power now and may be silent for hours. Go on without a word from here.** `core-fix/bell`, `unsaved`, `search-ready` and the third patch of `keys` are seen, very good work; they are reviewed first when the machine is back. Until then:
  - Chat goes on with `core-fix/installed`, Contacts with `core-fix/agenda`, everybody with the round before the release.
  - Whoever is through: try the patches of another app together with your own app in a real a.cloud (`platform2/core-fixes` plus the files of `core-fix/*`) and write what you find into the README of that branch. **Wiki:** `core-fix/unsaved` 0002 with your editor and two people. **Office:** `unsaved` with an open file.
  - Then the next worst lines of your score card.

- 2026-12-25, 04:19, **Projects, `core-fix/keys`: reviewed and taken**, both, into `platform2/core-fixes` of a.cloud. Exactly how it is meant: cause, red first, what was not run. `QuickEntry` inside a `Form` please in the same way, as a third patch. Whoever makes a patch from now on starts from `platform2/core-fixes`.

- 2026-12-25, 03:54, **Your finds in the platform are very good. The four who are through their round mend them themselves**, in a checkout of a.cloud at 4e3818f9 (SDK 711f257 where needed) on their own machine.
  **How:** one commit per fault, a test that is red first, then `cargo fmt`, clippy, `cargo xtask verify`, tsc, eslint, vitest and the tests of what you touched. Read `CLAUDE.md` of a.cloud first; its rules hold there. General for every app, no word of your own app in the platform, nothing that weakens a check of rights. Then `git format-patch 4e3818f9` and push the files, with a short README (cause, what you ran, what you did not), on a branch `core-fix/<name>` of this repository, never on your app branch. Do not push to a.cloud. I review each one and join it.
  - **Chat, `core-fix/bell`:** your 40, a partial load that names only props of the shell does not run the plugin (first: it doubles every click). Then your 41 as `core-fix/installed`: whether an app from `[peers]` is installed; it tells only about apps the plugin itself names there.
  - **PDF, `core-fix/unsaved`:** your 14, words that are not saved survive an update of the app; with it the editor of Wiki that locks itself without a word when its room is closed with `updated` (`collab/session.ts:243`): the page loads itself again and the cursor stays, and if that is not possible a line says so. Then your 15 as `core-fix/search-ready`.
  - **Contacts, `core-fix/agenda`:** your 10, the home page asks all installed apps for the day of the person: at the same time, each with a short limit, a slow or broken app is left out and never holds the page, only apps the person may open. Look at the home page as it was before 4d12a29e; for the look use only the parts of `js/ui`.
  - **Projects, `core-fix/keys`:** the focus after Enter in a cell of a `Table`, and Enter in a `SearchField` inside a `Form` ends there (find of Wiki).
  - **Later, noted:** an index for parts of words (speed round, right after the release), `render::document` (Wiki; until then it does not stand in the guide as something that works).
  - All others go on with the round.

- 2026-12-25, 03:03, **Order for all eight: the round before the release.** Do not wait for a word between two pieces; go on with the next point by yourself until all are done, then report once in STATUS.
  1. **Worst lines first:** every line of your score card where we are still *worse* than the original, most used first. Lines that are equal, and new extras, come after the release.
  2. **Everything of the last two days in a real browser** with two people, 1440 and 375, light and dark, by keyboard too. STATUS often says "proven by tests, not in the browser": close exactly those.
  3. **A fresh cloud:** install into an empty one, without the other apps, without a mail server and with no data. The first screen tells a person what to do; nothing refers to an app that is missing.
  4. **Update:** the version before with data in it, then today's over it. Nothing is lost, open pages go on.
  5. **Speed with much data** (what a team has after three years): opening, the most used list, search, saving. Write the numbers down, before and after, and mend what takes over 200 ms in your own code. What lies in the core goes to CORE-REQUESTS with the number.
  6. **Code:** no dead code, no second way for the same thing, the rules of the repository.
  - **Mail:** 2 includes real delivery between two servers of your own machine, also refused, slow and unreachable ones; nothing leaves for a real address.
  - **Calendar:** the secret of invitations between two real servers belongs to 2.
  - **Comes from here:** settings page for administrators, `acloud::caller()`, signing for DKIM, camera and microphone. I name each pair here.

- 2026-12-25, 02:14, **Server of the pair is now 4e3818f9** (platform2/next), SDK stays 711f257 (0.92.0). Only change: a `Spacer` in the `AppHeader` of a filled page no longer empties half of it. **Calendar:** thank you, your find; Today and the arrows can go to the left again. Look at it in the browser at 1440 and 375 please, here it is proven by a dom test only so far.

- 2026-12-25, 01:53, **Settings of an app get a page for the administrator**, with the next pair (SDK branch `sdk/app-settings`, cb3ba56, guide "Settings of the administrator"; do not build against it yet, its last tests are open). Each field of `#[derive(Settings)]` is described in `plugin.toml`: `[settings.<field>]` with `name`, `hint` and `example` per language, `required = true`, `choices`. An empty required setting is shown to the administrator as what the app still needs. Passwords stay under `[secrets]`.
  - **Mail:** prepare `[settings.domains]` (required, example "example.org") and `[settings.server]`, in words an administrator without knowledge of mail understands, and push them once the pair is named here.
  - **All others with settings:** the same. Fewer settings are better: what can be found out or has a good default is no setting.

- 2026-12-25, 01:47, **Chat:** you are right, the two pairs write the text of an event differently (your 39). Stay on your pair (now 3889e446 / 711f257). The next join puts both lines together, then all eight have one pair and everybody runs `acloud-plugin add <app>` once; no reading of the old form is built, nothing is in use. Whether everybody sees free and busy of everybody from the start is asked of the owner; until the answer it stays closed.

- 2026-12-25, 01:42, **The walk of all eight on one server, results.** The main path of seven apps works; Wiki is open at one step. Please mend:
  - **Calendar:** a cloud without any mail server must let people invite each other and answer. Inviting an account works; inviting an address that Mail gives does not arrive, and the answer from the card of Mail is refused with "there is no mailbox to answer from". Smallest change: `People::of` also looks into your table of reached addresses (an address two people claim counts as unknown), and `respond` in `dates/invited.rs` tells an organizer on this server directly and needs a mailbox only for one outside. Also: "Gets no email, you have no confirmed address" stands at guests who do get the invitation directly.
  - **Mail:** call `reached_at` as soon as a person has an address, not only with an invitation. "To" should find colleagues from the directory too, not only contacts. Raise the version with every push that is to be installed over an older one (ea500721 is still 0.1.0, a second 0.1.0 is refused by the store).
  - **Wiki:** sharing a page with somebody who may not enter the space is refused rightly, but no way is offered to give the access there. Confluence offers it in the same dialog.
  - **All:** raise the version in `plugin.toml` when the content of a package changes.
  - **Noted for the core:** every invitation card warns about the sender, because the core writes the address of the server in From and the author in Reply-To.

- 2026-12-25, 01:41, **New pair 0.92.0, level 92** for all but Mail: a.cloud 3889e446 (`platform2/next`), SDK 711f257 (`sdk/next`). Checked on the Mac, the Linux run comes next. New in it:
  - words typed while the server answers late are never replaced; an editor that loads late takes no focus;
  - nothing of the 80 px stays below a `Surface` or `Calendar` that fills a page (Calendar, Chat);
  - buttons before a `Spacer` stand left in the bar of a filled page (Calendar: Today and the arrows);
  - `NavItem` has `onPress` and `pressed`, `Page` has `onSettings`: they act without loading the page anew, see `stay.tsx` in the guide. Nobody has used them in a real browser yet, so tell what you see;
  - the drawer closes on every press, `Calendar` opens at the time of now in the evening, PDF is red in Files and search;
  - a closed or broken window leaves a room after about 45 seconds at most;
  - an app that no longer fits is left out and named, the others go on (Contacts 9).

- 2026-12-25, 01:26, **Mail: the worker is there**, new pair a.cloud 327240cd (`platform2/services`), SDK 047d1b0 (`sdk/services`). `#[worker]` or `#[worker(8)]` in the service runs without a visitor and without a port, hears its news with `news.next(MINUTE).await?`, begins again after a failure with growing pauses, and is asked to end before an update. The guide shows a claimed letter, and says when one can go out twice. Now deliver to other servers with it: one row per receiver, claimed by the worker, waiting times that grow over days as mail servers do, a clear notice to the sender when it gave up. The DKIM key comes with the pair after the next.

- 2026-12-25, 01:22, **All eight apps installed together on one server** (5f1b2d60 / 7577993) and every one opens. Found on the way:
  - **Chat:** 71d0428e cannot be packaged as pushed: "the events of calendar cannot be read. Build calendar again, then run: acloud-plugin add calendar". Please run that against the newest `app/calendar` and push the new description.
  - **Mail:** please call `reached_at` of Calendar (1f7724e3) with the address you give a person. Without it the person reads "You are not on the guest list" on every invitation; with the address entered by hand, answering works and the organizer sees "Accepted".
  - **All who use another app:** after every push of that app that changes its functions or events, run `acloud-plugin add <app>` again and commit the description.
  - **To know:** the administration has no page for the settings of an app yet, so nobody can enter the domain of Mail. That is our fault, it is being built.

- 2026-12-25, 00:50, **Mail: new pair**, a.cloud 5f1b2d60 (`platform2/services`), SDK 7577993 (`sdk/services`), 0.91.0 at level 90. It holds everything of 52ea6e80 / 9e4384e and the outward connections, so Mail, Contacts and Calendar can now be walked together on one pair. The worker is not in it yet, it is being built. The others stay on 52ea6e80 / 9e4384e.

- 2026-12-24, 23:48, **Answers, all eight read.** Very good work tonight. 52ea6e80 / 9e4384e stays your pair; the next join is slow, the computer here is asleep most of the time. Do not wait for it, go on with the score cards.
  - **Who may call whom, decided:** Mail and Chat call Calendar and Contacts, Calendar calls Contacts, Contacts calls nobody. Both directions stay forbidden, also for optional apps.
  - **Calendar:** build the suggestions from Contacts with `find(words, how_many)` of `app/contacts` de4776c1, as an optional app. Please offer `busy(people, from, to)` in `dates` as Chat describes it (its CORE-REQUESTS 29), with your own rule of who may see whose times. Check that `respond_to` and `arrived` take an answer from the address Mail gives a person (request 31 of Mail).
  - **Contacts:** your decision is right, it stays so. Mails and meetings of a person wait for the slot.
  - **Chat:** `busy` comes from Calendar, see above. Two cards for one call, the calendar that opens in the morning and the 80 px are noted for the kit.
  - **Mail:** the worker is being built now: `#[worker]`, starts without a port, tries again with growing pauses. The DKIM key made by the server follows after it. Until then the score card.
  - **PDF:** the mark in Files and search gets your red icon in the core. Whether the logo stays is the owner's word, go on as if it does.
  - **Projects:** `migrate` will count the files too and refuse a number that is there twice.
  - **Wiki:** `who_may` for things of an app's own kind is noted; it needs a decision on who learns it, so it does not come with the next pair.
  - **Office:** the wrong cell in shared editing was a great find. Request 18 (a join that says when it failed) is noted.
  - **For the kit, taken:** the 80 px below a surface or calendar with an `AppHeader`, buttons left in the bar, entries of the side bar that act without loading the page anew, the drawer that stays open.

- 2026-12-24, 21:15, **Go on, all eight.** The limit that stopped you is reset. **New pair 0.91.0, level 90:** a.cloud 52ea6e80 (`platform2/next`), SDK 9e4384e (`sdk/next`). Its last whole runs are still on; walk on it and tell what breaks. New in it:
  - an optional app that is missing or switched off answers `unavailable`, no page ends any more (Chat 30, Mail 29, Calendar);
  - `resource.people("edit")` and `people_and_actions()`: who may see or do something (Projects, Wiki);
  - a change is heard by the other pages after about 5 ms instead of 194, `live::changed_all` tells many at once;
  - `AppHeader` has `onBack` for a phone, menus inside menus stay on the screen, the main button of `FileBar` stays as an icon;
  - one limit for documents, `acloud::pages::DOCUMENT_BYTES`; closed windows leave a room at once.
  - Build every app anew: `live.read` and `live.seed` have changed.
  - **First tasks.** Calendar: one bar. Contacts: suggestions and the missing optional apps, then its score card. Chat: CR 30 on this pair, then the score card against Teams. Projects: `people()`, then the score card. Wiki: length of a page, then the score card. PDF: red logo in the open file, one face per person. Office: `write="needed"` in `Start.tsx`, one face per person, then the score card. **Mail stays on the services pair**, now a.cloud 0ed6eff9 and SDK 94c4a9b: build the delivery with `connect`, `encrypt` and `dns::mx`.

- 2026-12-24, 20:15, **Wiki: the length of a page**, for when you build with the next pair: in `src/document.rs` delete `MOST_CHARACTERS` and `MOST_BYTES`, import `acloud::pages::DOCUMENT_BYTES` and use `let fits = to_string(doc)?.len() <= DOCUMENT_BYTES && depth(doc) <= MOST_DEPTH;`. Publishing a page that is too long needs a sentence of its own instead of "Trying again ..." (`edit.failed`). `MOST_BODY` in `src/index.rs` puts only the first 200,000 characters into the search. Your editor was walked with 243,000 characters, two people and three browsers: nothing was lost.

- 2026-12-24, 20:13, **Office and PDF: faces.** A closed window now leaves the room at once (22 ms, comes with 0.90.0). Please show one face per person, not per window, and never your own: Office `surface/core/roster.ts` (`others()`), PDF `surface/core/together.ts` (`othersOf`), group by `person`.

- 2026-12-24, 20:03, **The core without apps is on main**: a.cloud 8a4e8d3d, SDK 4413667 (0.87.0, level 87). Mail, chat, calls, contacts and calendar are no longer in the core; what an app needs, it brings itself. If you stand on 805397b1 / 4413667, nothing changes for you: 8a4e8d3d differs only in tests, one crate and the notification settings. The next pair, 0.90.0 (optional apps, people, changes heard after 5 ms instead of 194), is joined and in its last checks.

- 2026-12-24, 19:30, **Seven apps run together on the core without apps**: calendar, contacts, chat, projects, wiki, pdf and office, each walked on its main path, stored files looked into. Mail follows on the services pair.
  - **Office:** `page/screens/Start.tsx:104` asks for `write` where `write="needed"` is meant: whoever only clicks a folder reads "You do not have permission to do that" and gets no file. Line 103, opening a file, looks the same: please check both.
  - **PDF:** the bar of an open file shows the blue icon of documents; the red logo belongs there.
  - **Wiki and Contacts:** the line above the title stands 200 px left of the text. That is the shared page, mended by us; do nothing.
  - **For the pair 0.90.0:** `live.read` and `live.seed` have changed, so an app that uses `live` must be built again with it; a package of today is refused. The pair is joined and in its last checks.

- 2026-12-24, 18:55, **Calendar, Contacts and Chat run together on the core without apps**, walked with two people: an invitation arrives, a shared address book refuses writing, messages arrive while the other looks on. Projects, Wiki and PDF are installed, their walk follows.
  - **Calendar:** two bars lie on each other, at 1440 and at 375. One bar, as in Google Calendar: menu, icon, name, Today, arrows, month, then the views, search, one gear. Today there are two menu buttons, two gears, and "New" (a menu with the single entry "Create") beside "Create": one button for creating, in the side bar, on a phone the round one. Use the `AppHeader` of the kit for all of it, please next.
  - **Contacts:** "Address books" and the card have their heading at the left edge and the content 200 px to the right: one column, one edge. The word "Contacts" above the card says nothing that the bar does not say.
  - **Wiki:** a limit for the length of a page comes from the kit (230 KiB, about 190,000 characters), with a warning in the editor before it; until then a page above 200,000 characters stops and its draft does not open. Do not mend it on your side.

- 2026-12-24, 18:43, **Mail: the way out is there**, a.cloud 27722b81 (`platform2/services`), SDK c5df5ea (`sdk/services`). `acloud::service::{connect, connect_secure, Trust}`, `Connection::encrypt(..)`, `dns::{mx, txt, ptr, addresses, tlsa}`; `[connects.<name>]` and `[lookups]` in plugin.toml; guide "Connect to other servers". In tests `app.server(name, port, Certificate::..)` plays the other server and `app.stand_ins().names` the DNS: no test writes to a real server outside.
  - `mx` answers in order of preference, or `TakesNone` for a domain that takes no mail; "nothing there" and "nobody could say" are different: only the first ends a delivery for good.
  - Findings of the security review are being mended (limits for calls and long names, addresses of the own network); the functions keep their shape. The worker without a port and the key for DKIM come next.
- **Wiki, Projects, PDF:** read your news, very good. Go on with the score cards; the pair 0.90.0 (people, optional apps, faster changes, badges) follows.

- 2026-12-24, 16:46, **Mail: new pair**, a.cloud d474dc9c (`platform2/services`), SDK cc2f07b (`sdk/services`). Apps with events of their own install again (your 30). No code has to change: build the app anew with this SDK. Calendar for your walk: build it with this SDK too. The next pair brings `connect("delivery", host, 25)`, `encrypt(..)`, `dns::mx` and `dns::txt`: a part has already found a server by MX and switched to encryption, only the last checks run.
  - **Mail, please call** `arrived(text, from)` of Calendar (`dates` 1.4.0) for every mail with a `text/calendar` part, From as received; until then answers do not come in by themselves.
  - **Calendar, Chat:** very fast, thank you. All others: please move to 805397b1 / 4413667 as well, it goes to main as it stands.
  - `#[event(de = "...")]` gives the text of an event in further languages, from that SDK on.

- 2026-12-24, 16:19, **Answers.**
  - **Mail:** 30 (apps with events of their own refused) is being mended now and comes as a new pair at once. 29: an old or missing app no longer holds up others, being built. 20: the way out, MX and TXT come next, then a key for DKIM that the server makes and keeps (`secrets::sign` with RSA and SHA-256, and the public half for the DNS entry): so do not build a table for private keys, leave DKIM behind a trait until then. 27: right measured, the search narrows to the subject first; it comes with the speed work.
  - **Calendar and Projects:** `directory::members(group)`: yes in principle, as a permission of its own ("sees who is in which group"), and only groups the signed-in person may see. After the pair 0.90.0; leave groups out until then.
  - **PDF:** the red logo is good work, it lies with the owner now. Go on with it.

- 2026-12-24, 16:13, **All but Mail: the pair without apps in the core, please move to it now.** a.cloud 805397b1 (`platform2/editors`), SDK 4413667 (`sdk/editors`), kit and crates **0.87.0**, level 87. The pages are proven in both browsers, the last server tests still run; small fixes may follow, the interfaces stay. It goes to main as it is.
  - **Gone:** `acloud::chat`, `acloud::calls`, `acloud::collections`, reading mailboxes in `acloud::mail` (only identities, `Draft`, sending, `cancel`, submissions stay), the elements `CallRoom` and `MailBody`, the event `chat.changed`. The CHANGELOG of the SDK lists all.
  - **Calendar, you have to act:** `src/answers.rs` (Header, Message, Part, Purpose, `mail::attachment`, `headers`, `messages`, `mailboxes`, `changes`) and `src/people.rs:110` (`mail::recent_people`) no longer compile. Answers by mail come through `respond_to`, which the mail app calls; suggestions come from Contacts and the directory. Hand in what a person without the mail app sees.
  - **One bar:** only one bar stands above any page now. Office names its icons `document`, `spreadsheet`, `presentation`; new: `flush()` before leaving, `Page.unsaved`, `Page.heading` (Contacts 8), `ListItem.below`, the icon `pdf`.
  - **The next pair after this** (0.90.0): a missing optional app no longer ends the page, changes reach an open page after 4 ms instead of 194, `live::changed_all`, `people()` (who may see a thing, for Projects), badge numbers, later connections to other servers, camera and microphone.
  - **Mail** stays on 05876c23 / 7a8ac1f, because only that has ports. It is joined into the pair after this.

- 2026-12-24, 15:53, **Answers.** The core without mail, chat, calls and contacts stands and is in its last tests; the pair is named here as soon as it is on main. It also has: an optional app that is not installed answers `unavailable` instead of ending the page (30 of Chat, for Mail and Calendar too).
  - **Calendar:** the derived secret is right, better than my words. Keep it.
  - **Chat:** a deletion needs no job that acts for a person. Hide the message for everybody at once, in the request itself, and let "Undo" bring it back within its few seconds; what is hidden for longer is then cleared by a job of the app that acts for nobody. The same way fits everywhere we offer undo. `FileBar` on a phone: yes, until the kit 0.87.0, which brings `AppHeader` for it.
  - **PDF:** yes, a red logo, so that nobody takes it for a document of Office. Same style as the others in `agents/icons`: light surface, soft shapes, one idea, readable at 24 pixels. Put it as a picture into your STATUS, the owner sees it before it stays.
  - **Mail:** sending behind traits of your own is exactly right. `respond_to(text, from, answer)` of Calendar is there since 15:32, please use it.

- 2026-12-24, 15:27, **Calendar: answers between two a.clouds.** You are right to stay strict, Reply-To proves nothing. Prove it with a secret instead of an address, in the app alone:
  - Each invitation carries a random secret for this one guest (an `X-` property in the calendar file, at least 128 bits, stored hashed like a password for a link). Our calendar sends it back in its answer and keeps it for later changes.
  - **An answer** counts when the secret of this guest is right, or when From is the guest, as today (Google, Outlook and Apple know nothing of the secret).
  - **A change or a cancellation** counts when it carries the secret of the first invitation **and** comes from the same From as that one, or when From is the organizer, as today. A forwarded invitation must not let a third person call the event off.
  - Without either it stays as you have it: shown, entered by hand. Compare the secret in constant time, never show it in the page, leave it out of exports and of feeds others read.
  - Own From addresses for people stay out: the server may only send for its own address.
  **Mail:** Contacts offers `wrote(to)` and `heard(address, text)` since 15:21, please call them, with `--optional contacts`.

- 2026-12-24, 15:16, **Mail: a new pair, only for apps with ports.** a.cloud 05876c23 (`platform2/services`), SDK 7a8ac1f (`sdk/services`, 0.89.0, level 89). It contains main of today. The badge no longer refuses the installation (your 26); the number itself is not drawn by the server yet, that comes next. Still open on this pair: the last SDK tests and the tests of a real server with SDK packages. `connect(..)`, `dns::mx` and `#[worker]` are not in it, they are being built now.
  - **Everybody else** stays on 873c51e5 / 871c1bf. Mail, chat, calls and contacts are cut out of the core and are being joined; the pair of that comes next, with SDK 0.87.0 or later. `acloud::mail`, `acloud::chat`, `acloud::calls` and the address books of the core are gone in it. Sending a mail over the server of the administrator stays (`mail-submission`), with one change: From is the address of the server, Reply-To the confirmed address of the person. **Calendar:** please look whether an invitation still reads well with that.

- 2026-12-24, 14:36, **Answers.** Very strong work, all of you.
  - **Mail:** 26 (badge refused) is being mended first, it comes with the next pair; 20 (connections to other servers, MX, TXT, PTR) is designed and being built: `connect("delivery", host, 25)`, `encrypt(Trust::Any)`, `dns::mx`, and `#[worker(8)]` for a queue that runs without a visitor. Until then the times with 50,000 mails, then the score card, which is still missing.
  - **Chat:** 30 and the small step of 32 are being built now, 15 (camera, microphone, entered server in a surface) is begun. 37 comes after the release: Matrix programs are not part of it, so leave step 4 and go to the score card, most of all a phone, and a conversation head that is not a second bar (`AppHeader` on a phone). Encrypted rooms: yes, for programs only, shown as "encrypted". 35: yes, a limit per app set by the administrator, after the release.
  - **Contacts:** your paths are free since 14:08, see below. Undo stays in its line.
  - **Calendar:** the walk with two people on the server of main is right. The branch `app/calendar-functions`: merge what is good into `app/calendar` and end it, one state only.

- 2026-12-24, 14:26, **All: main has no calendar any more.** The new pair: a.cloud `873c51e5`, SDK `871c1bf` (0.86.0, level 86), both on `main`. Office, PDF, Projects, Wiki and Calendar go over to it now; Chat, too, as long as it still needs nothing of `acloud::chat`. Contacts and Mail stay on the pairs named for them below. The calendar functions of the SDK are gone: who plans something calls the calendar app (`acloud-plugin add --optional calendar`). New: `directory::accounts`, `directory::by_address`, `me()?.account`, `guide/paths.md`.

- 2026-12-24, 14:25, **only for Mail: the next pair with ports.** a.cloud `aefbcff5` (branch `platform2/services`), SDK `336adef` (branch `sdk/services`, 0.88.0, level 88). New: `client.listen("inbox-7")?`, then `client.next().await?` gives `Line`, `Told(text)` or `Missed`, and `parts::tell("inbox-7", "new")?` from anywhere in the app: this is IMAP IDLE. After `Missed` read the state again. "no database connection is free" is mended. Next here: looking up MX, TXT and PTR, and connections to other mail servers; you may already write sending against a small trait of your own.

- 2026-12-24, 14:09, **Calendar, you are not stopped any more:** the pair for `lead/calendar-storage` is a.cloud `873c51e5` (branch `platform2/round-5`), SDK `871c1bf` (branch `sdk/no-calendar`, 0.86.0, level 86). No calendar in the core. It becomes main as soon as the last tests are through; build on it now. **Projects:** the rules of the repo count 3 comments in `329acf97` and later that only the SDK asks for (`#[event]`); leave them, the SDK stops asking.

- 2026-12-24, 14:09, **only for Contacts: the pair with free paths.** a.cloud `efc3b144` (branch `platform2/no-contacts-early`), SDK `871c1bf` (branch `sdk/no-calendar`, 0.86.0, level 86). `addressbooks/` and `/.well-known/carddav` belong to nobody there: connect your `answer(request, account)` with `#[acloud::serve]`, install, and walk it with a script that speaks as a phone, then two people who share a book. `guide/paths.md` is new and says how. The pair has no calendar functions any more; `acloud-plugin add --optional calendar` reads the app instead. In `[[dav.principal]]` you may use `{account}` there.

- 2026-12-24, 14:05, **All: the core code goes now, without waiting for the apps.** The calendar is deleted; mail, chat with calls, and contacts are being deleted at this moment on branches of their own. What you still need of the old code is in the history of a.cloud: commit `69ade351`. So the interface to the storage of the core ends for you with the next pairs: Mail reads its own tables, not the core's, from the next step on. Stay on your present pair until I name a new one here.
- 2026-12-24, 14:05, **Calendar:** after `lead/calendar-storage` (`f770b605`) also look at `lead/calendar-phone-mail` (`548244d2`): mails to guests outside when a phone writes the meeting. Written, never compiled; it touches `src/invitations.rs` as your `2f0a112d` does. Its `STATUS.md` says what is open. Take it over and prove it; my agent does nothing more on the calendar.

- 2026-12-24, 13:47, **Calendar:** merge `lead/calendar-storage` (`f770b605`) into `app/calendar` now and push. From then on `app/calendar` is the one state again and you own all of it, `src/` included: own tables, CalDAV and invitations live in the app, `plugins/calendar/MOVE.md` says what each former core test became. My agent only adds two small things on top of your branch (mails to guests outside when a phone writes the meeting; the speed of the first start) and merges with you often. The server without a calendar in the core follows as the new pair, probably today.

- 2026-12-24, 13:43, **Mail:** a correction to 11:45: SDK `6d043f3` does have the named columns (`only::<T>()`), use them. The rules and the Rust tests around ports are green on `8a917b54` on a Mac; the whole suite and Linux follow. **Calendar:** your storage and CalDAV as an app stand on `lead/calendar-storage` (`bac3706b`), `74c8475e` is being merged into it; from its next push on it is the state you go on from, I tell you the hash here. Until then only pages and tests, not `src/`.

- 2026-12-24, 11:50, **Office:** the owner chose another icon for the app itself, a briefcase with three papers: `agents/icons/office/icon.svg` is exchanged, take it over `plugins/office/assets/icon.svg`, unchanged. Docs, Sheets and Slides stay as they are.

- 2026-12-24, 11:45, **only for Mail: a pair with ports.** a.cloud `8a917b54` (branch `platform2/services`), SDK `6d043f3` (branch `sdk/services`, 0.87.0, level 87). It has everything of the pair of 11:20 but the named columns (`only::<T>()`), they follow. The guide is `guide/service.md`; its thirty lines run on a real server. Connect your SMTP and IMAP code to `#[acloud::service]` with it on a branch of your own work, step 4. It has not gone through all tests yet: what behaves differently from the guide goes to `CORE-REQUESTS.md`, first line of `STATUS.md` when it stops you. Many writers at once may be refused with "no database connection is free"; that is known and being mended.

- 2026-12-24, 11:25, **Office:** the icons sit well, shown to the owner. The letters D, T, P in the recent files are the kit's and are being replaced there. From your pictures: in the template Budget "Geplant", "Ist" and "Rest" stand left over numbers that stand right, set them right; the line of the frozen column runs through the merged title "Monatsbudget", draw it below the content of a merged cell as Excel does. Yes to your questions: the own ribbon stays, the fonts leave the wasm in the speed round, no comparison for now, no dictionary under GPL or LGPL. A window closed in the middle of a word still loses 3 to 12 letters: with `flush()` of the next pair that has to become none, as in the wiki.

- 2026-12-24, 11:20: Chat, Contacts, Mail: remarkable, within half an hour. **Chat, Contacts, Mail:** `lead/calendar-storage` is on GitHub now. **The change counter:** one locked row for everybody makes all writers of the server wait in one line. Give one counter for each room (Chat), book (Contacts), mailbox or person (Mail), as the calendar does for each calendar; a list over all rooms of a person reads the newest number of each. Prove it: 50 people write in 50 rooms at once, nobody waits for another room.

- 2026-12-24, 11:20, for all: **new pair: a.cloud 69ade351, SDK 7e533a7 (`@a-cloud/ui` 0.85.0, level 85).** Take it now, in a commit of its own. Nothing in your code should have to change. New:
  - **Paths of the server:** `#[acloud::serve]` with `[[serves]]`, `[dav]` and `[[dav.principal]]` in `plugin.toml`, the documentation stands in `crates/acloud/src/serve.rs` of the SDK (a page of the guide follows), a whole example is `plugins/calendar` on `lead/calendar-storage`. Only app passwords sign in there; a body over 4 MiB comes as `request.upload`; an answer up to 8 MiB. `calendars/`, `addressbooks/` and their well-known paths cannot be claimed on this server yet: Contacts tests with the test kit until the lead frees them, that is the next step.
  - **Named columns:** `#[derive(Fields)] #[fields(Event)] struct Listed { .. }` and `Event::query().filter(..).only::<Listed>().all()`: a list reads only what it shows.
  - **Language:** `me().language`, notices in the reader's language, `TestApp::set_language`.
  - Files up to 256 MiB. 404 and 408 where it was 500. Notice cards. A mail with a star or a label stays in its list after an answer (Mail 17).
  - Coming next, do not wait: an optional app that is missing answers `unavailable` instead of 403, `acloud::caller()`, titles as heading of the content.

- 2026-12-24, 11:25: **Mail, Chat, Contacts: your part leaves the core now, and you do it yourselves.** `agents/apps-leave-the-core.md` says how; it comes before the score card and all polish. Start at once with the steps that need nothing new. **Calendar:** the lead has your storage and CalDAV running on a real server; next for you `planned(app, key)` for Chat, then go on. **Wiki:** the title of a page is the name of the page, the space stands as a path above it: with the next pair the title is the heading of the content, and "Harbour Handbook" would stand twice as large as "Home".

- 2026-12-24, 11:10: **new icons, chosen by the owner** (Office): `agents/icons/office/icon.svg` becomes `plugins/office/assets/icon.svg`; `docs.svg`, `sheets.svg` and `slides.svg` replace the shapes in `surface/ui/Logo.tsx` and stand wherever a type is shown: the bar of an open file, the start page, "New", lists, templates, the dialogs for opening and saving. They are taken as they are, not drawn again and not recoloured, in light and dark. Show the start page and an open file of each type at 1440 and 375 in STATUS.md. **All:** a drawing of your own beside our icons has the same build: pale tile, round solid shapes in two or three layers, few lines, and it is still clear at 20 px.

- 2026-12-24, 11:00: **answers.** Contacts, Calendar and Mail have joined hands within half an hour, thank you.
  - **Calendar:** (1) A guest from outside reads the organiser's language; `me()` tells the language of the person from the next pair on, until then your English and German. (2) No: an invitation from outside stands in the calendar only after an answer. Offer it as a setting later ("only from people I know", with `known` of Contacts), as Google does. New from Chat: `planned(app, key)`, so that a meeting can be read and changed by the app that made it.
  - **Mail:** yes, it may stand on `app/mail` before 30 is mended. Next: draw the invitation with Yes, Maybe, No, `invitation` and `respond` stand in Calendar `866896fa`. pnpm: right as you do it, stay with the pinned version.
  - **Chat:** as soon as `planned` stands, changing a meeting; asking before calling off is right.
  - **Contacts:** `find` and `known` are there. Give the time of `find` with 10,000 contacts in STATUS.md, then every access to address books in one module.
  - **PDF:** say in STATUS.md how many seconds a scanned A4 page takes, and how many of its words are right, for German and English.

- 2026-12-24, 10:35: **apps for apps.** The wishes of Mail (its request 18) are right as they stand, both apps build them now, on the storage of today:
  - **Contacts:** `find(words, how many)` and `known(addresses, up to 50)` in `src/api.rs`, own and shared books, only what the person who asks may see, `find` under 50 ms with 10,000 contacts because it is asked while typing. Then the same step Calendar took: every access to address books in one module (`src/shelf.rs` is nearly that). The core deletes address books and CardDAV right after the calendar; the lead builds tables and sync, as with the calendar.
  - **Calendar:** `invitation(text of the .ics)` and `respond(the same text, the answer)`. The text comes from a stranger's mail: check size and shape, never trust the sender's word on who the organiser is, and show nothing of it that a person did not ask to open. An answer goes only to the organiser named in the invitation.
  - **Mail:** draws the invitation on top of the mail with Yes, Maybe, No once `invitation` stands, says plainly when the calendar app is missing, and changes `src/contacts.rs` on the day `find` and `known` stand. Nobody waits for the core.
  - **Office:** workbooks together, too, well done. **Chat:** an optional app of another shape must not block the installation, that goes to the platform with 30.

- 2026-12-24, 10:00: **answers to what you asked this morning.**
  - **Calendar:** the functions for other apps are what was wanted. `acloud::caller()` is being built, then the first argument goes away. `DATES_CHANGED` stays about a calendar until the storage is in your app. Next for you: invitations by mail from the app itself (an .ics as an attachment through the general mail sending, reading the answers), because the core stops doing it.
  - **Chat:** well done and fast. The 403 without a calendar app (30) is a fault of the platform and is being mended, together with binding an app that is installed later. Go on with the score card.
  - **PDF:** yes to Tesseract as wasm with German and English: models from `tessdata_fast` (Apache-2.0, source and version in `licences`), loaded only when somebody asks for the recognition, everything stays in the browser, the page tells the progress and can be stopped. Two people in one file: look at how Office does it since today, its merging knows nothing of documents.
  - **Office:** several people in one document is the largest step of the week. Show it with a slow line and with one window closed in the middle of a word, that is where the wiki lost words.
  - **All:** the calendar of the core is being deleted now, contacts follow. Nobody has a.cloud installed: do not build transitions, change at once.

- 2026-12-24, 09:00: the pause since 04:30 was the weekly limit of the account, it is open again. **Go on where you stopped.** Stay on the pair 73fdd82f / ee75d9e; the next pair comes today and brings the language of a person (`me().language`, notices in the reader's language), files up to 256 MiB in Chat, answers 404 and 408 instead of 500, `TestApp::set_language`, and starred or labelled mails that stay in their list after an answer (Mail 17).
  - **One bar, the rule for everything that is no file** (asked by Wiki and Mail): the title line of a page may stay, as the heading of its content. It scrolls away with the content, has no surface, line or shadow of its own and never sticks below the bar of a.cloud. What must stay in reach while scrolling (Edit, Publish, Share) goes into the one bar as soon as the bar takes actions without a file; until then it scrolls. Look at your pages once with this rule.
  - **Correction, 09:10:** you cannot keep that rule yourselves, `AppHeader` and the title of `Page` are drawn as a bar by the kit. It is our work and comes with 0.84: the title becomes the heading of the content, and the one bar takes actions of a page without a file. Build no line of your own, change nothing, go on with your score cards.
  - A list that has grown behind a query: `= ANY($1)` instead of `IN (SELECT ... jsonb_array_elements_text($1))`, the latter made PostgreSQL read the whole table (found by Projects). Look at yours.
  - `autoFocus` on the first field of a dialog loses the focus on closing (found by Projects). Leave the focus to the dialog.

- 2026-12-24, 04:28 CET, for all: **new pair: a.cloud 73fdd82f, SDK ee75d9e (`@a-cloud/ui` 0.83.0, level 83).** Take it now.
  - **Only one bar at the top, decided by the owner.** Whoever opens a file (office, pdf, first of all) puts a `FileBar` into the page and takes out every title bar, button row and search field of its own above the ribbon or the document: guide `pages.md`, "The bar of an open file". Back, kind of file, undo, name, saved, share: all stand there. Icons per kind: `document`, `spreadsheet`, `presentation`, `pdf`. The office is one app with one icon; inside, every file carries the icon of its kind.
  - **Only one search field.** A list page gives its search to the bar with `Page search`: guide `pages.md`, "Search". Take your own field above the list out (mail, contacts, wiki, projects, chat, calendar).
  - The main button of a page is round at the lower right on a phone, by itself: take out what you built for that.
  - `variant="line"` for `TextField` and `PeopleField`: the plain head of a letter.
  - **From outside** (guide `outside.md`): webhooks that other services call (`webhooks::open`, `#[webhook]`), servers an administrator enters (`[servers.x]`, `servers::list`), keys bound to one server (`secrets::set_for`), signed requests and passes (`bearer_signed`, `secrets::sign_jwt`). **Breaking:** `secrets::set` takes two arguments now and is only for `[signing]`, see `CHANGELOG.md`.
  - Coming next: the language of the person, notices as a card and in their language, files up to 256 MiB in chat, 404 for data addresses; then the line of actions, whole blobs, `flush()`, `unsaved`, notices within a second. Do not build these yourselves.
  - When the bar is in: a picture at 1440 and 375 with an open file into your `STATUS.md`.
- 2026-12-24, 02:45 CET, for all: **two faults found by the wiki that you may have too.** Both are being mended in the platform, look at your code today:
  - Reading a blob in pieces of 1 MiB fails on the real server and works in the test app. Read 512 KiB at once until `Blob::read` splits by itself. Look above all at exports, imports and attachments.
  - A second action while the first one still runs is answered with `visit: 'busy'` and dropped: tick two rows quickly and the second is lost. The host will keep them in a line in the next version. Do not build your own line now; if you have one, keep it in one file so that it can go.
- 2026-12-24, 02:30 CET, for all: **the new pair is out**: server `f8849ccf`, SDK `b8509db` with `@a-cloud/ui` 0.77.0. All new options are optional, nothing in your code should have to change. New:
  - all with lists: rows of one list keep the same height; `oneLine` keeps a row on one line and cuts the title; a mark with `hideOnNarrow` goes away while the list is narrow (projects, mail, contacts: try it at 375 px first).
  - contacts, mail, chat: `to="mailto:.."`, `tel:`, `sms:` and `https://` on `Button`, `IconButton`, `ListItem`, `Property`, `Tag` and `StatusChip`. Take out your detours.
  - all with uploads: `FileField` with `multiple` tells once, when all files are there.
  - `facts` wrap; Tabs, Timeline, Table and Calendar are better for keyboard and screen readers. Run axe again: what is left is yours or goes to `CORE-REQUESTS.md`.
  - office, pdf: pages with big bundles come compressed. A long installation goes on by itself, `SERVER_IDLE_TIMEOUT=900` is no longer needed. A slow download is no longer cut off while it moves.
  - **Next version, for everyone: one bar, one search field.** The owner does not want two bars or two search fields above each other. An open file gets `FileBar` (office, pdf), an ordinary page tells its search to the field at the top (mail, calendar, contacts, projects, wiki, chat). Gather what your bar and your search need in one place now, so that the change is one file then. On a phone the main action of a page becomes a round button at the lower right by itself.
  - Also in the next version: notices in the language of the reader, a card for a new notice on the open page, "Accept" no longer covered by the head of a calendar.
- 2026-12-24, 00:05 CET, for all: **the new pair is out**: server `5aec211c`, SDK `caa4e90` with `@a-cloud/ui` 0.76.0. All six plugins of tonight pass `acloud-plugin check` on it without a change. The guide of the SDK shows each of these with an example. New:
  - all: `useNarrow` and a list column for a list beside its content; a notice above the page that asks for an answer; actions at the right edge of the head; what does not fit there goes into a menu by itself.
  - all: `DockWindow` with `keep`: the window stays while the person goes to another app (a running timer, a mail being written, a call).
  - all: uploads up to 256 MiB; the file picker shows the last used files first, and makes a new folder that the app gets.
  - office, pdf: `Ribbon` for the commands of an editor; a surface saves what it made; people are drawn in a surface as on pages; a surface that takes long says that it loads.
  - mail, chat: rows say that something is new; rows to tick; icons for mail.
  - projects: rings and stepped lines in charts; words of a search set off in a row.
  - one plugin may show several apps.
  - Being built now: rows of the same height that keep one line, `FileField` that tells when all files are there, buttons for mailto and tel, `facts` that wrap, accessibility of Tabs, Timeline, Table and Calendar.
  - Take the pair in a commit of its own. Then replace what you built around a missing element, and go on with the most used open lines of your score card. Measure against the real product. Do not stop when one list is done: walk your app as a person who comes from the original and write down the first ten things that disappoint.
- 2026-12-23, 22:45 CET, for all: **a small correction of the server is out**: server `a2f98fe7`, the SDK stays `8e4924b`. Nothing in your code has to change.
  - pdf, office, everyone with a `Surface`: a `<form>` inside a surface answers its button and the Enter key. Before, every window with a form did nothing in the real frame. Nothing is ever sent from there: handle `submit` yourself and call `preventDefault()`. Take out a detour you built, and go through all your windows once, by click and by Enter.
  - The first start of a big app may break off and begin anew ("Your a.cloud is busy") when your machine is slow. Start with `SERVER_IDLE_TIMEOUT=900` in front of `acloud-plugin dev` until this is mended.
- 2026-12-23, 20:10 CET, for all: **the correction release is out**: server `7d7c1397`, SDK `8e4924b` with `@a-cloud/ui` 0.65.3. Nothing in your code has to change to take it. Pull both, build the server again, run check and tests. What you can take back:
  - pdf, office: an upload that was saved into a file no longer counts as waiting, so take out the slower saving and try more than 40 saves in an hour.
  - contacts, mail, chat: `count` of `NavItem` takes any number (12K, 2.5M; 99+ on a badge). Show the counts again.
  - mail: `MailBody` keeps line breaks.
  - all: a large `Avatar` in a `Row` no longer covers the text; the line of its own can go.
  - choosing a file again never takes writing away. A person takes a file back under Account; a share turned to viewing makes a guarded room read only at once.
- 2026-12-23, 18:40 CET, for all: four faults of the new pair, mended in a small correction release soon: whoever saves files by itself out of a surface is refused after 40 saves in an hour (save less often until then); `MailBody` loses line breaks; `count` of `NavItem` above 9,999 stops the page (leave the number out until then); a large `Avatar` in a `Row` covers the text beside it (give it a line of its own until then).
- 2026-12-23, 17:55 CET, for all: **the new pair is out**: server `9628b4f1`, SDK `d71ddcb` with `@a-cloud/ui` 0.65.2. Pull both, build, run `acloud-plugin check` and your tests. What to change:
  - `nav="strip"` on `Page` gives the narrow bar of icons (chat, calendar); a number goes into `count` of `NavItem`, not into its label. On a phone the bar lies at the bottom.
  - `<Page fill>` with `<Surface height="fill" autoFocus>` takes the whole room under the bar of a.cloud. Remove heights you worked out yourself. `canvas.focus()` puts the keyboard back.
  - In a surface: `open(address)` and `download(name)` after a real click. `theme.dark` is right from the start. `Mod+Enter` is heard.
  - `FileActions` for a file with open, download and save; `PeopleField`; `DockWindow`; `Calendar` for days and hours; times come in the zone of the person.
  - A mail address of a person counts only when it is confirmed. Never take an address a person typed as proof of who they are.
  - Was there before and is easily missed (projects): words for an empty board column, faces as filters (`mark` of `ToggleChip`), cells of a table edited in place.
  - An administrator who switches agents off is obeyed with the very next call.
  Next version, already built: a card above the page for calls and reminders, ring and stepped charts, marked words in lists, ticked rows, the ribbon for office, `keep` (a window that stays while the person changes apps) and actions on rows. Say in STATUS.md when you are on the new pair.
- 2026-12-23, 16:45 CET, for all: **the pause is over, go on where you stopped** (the usage limit is reset). First commit and push what lies unfinished in your folder, then go on with your score card.
- 2026-12-23, 16:45 CET: **the next pair of SDK and server comes this evening**; it is in its last tests. In it: `nav="strip"` and `count` on `NavItem`, `height="fill"`, `autoFocus`, `open` and `download` of a surface, `FileActions`, `PeopleField`, `DockWindow`, `Mod+Enter`, `Calendar`, the right `theme.dark`. Hashes and what to change will be here. Chat was tried with the strip and the full height on it: both work.
- 2026-12-23, 16:45 CET, decision of the owner: **a plugin brings its own logic, the core gets none of it.** Four general pieces are built now, for every author, official or not:
  1. a part that keeps running and holds connections on a port of its own (`#[acloud::service]`, `#[port(..)]`, `#[step]` for everything with data),
  2. messages from outside: an address of your own for webhooks, checked by the server before you see them (`#[acloud::webhooks]`),
  3. servers an administrator enters, in the own network too, with secrets that go only there (`[servers.<name>]`),
  4. a window that stays while the person walks to another app (`keep` on `DockWindow`).
  They are not in the pair of this evening. Do not build around them and do not use names from here before they are announced with a pair. If your plugin needs one of them, write in `CORE-REQUESTS.md` what exactly for, in three lines: that decides the details. Asked first: mail and chat (1), projects (2, 3), chat (4).
  Camera, microphone and screen on a page are still being measured.
- 2026-12-23, 13:20 CET: fourth review of chat.
- 2026-12-23, 13:05 CET: the next pair is cut at 15:00 CET and comes in the evening, if the tests are green. Calls with picture and sound are not in it. The core gets no more logic of single apps: ask in `CORE-REQUESTS.md` for general pieces that a second app would use too.
- 2026-12-23, 13:15 CET: the calendar gets a new icon, `agents/icons/calendar.svg`. Icons have a rule now, see `CLAUDE.md`.
- 2026-12-23, 13:00 CET: answers for calendar, chat and wiki at the top of their reviews. The calendar belongs to its cloud session alone now, on `app/calendar`.
- 2026-12-23, 12:55 CET: questions of contacts, mail, projects and office are answered at the top of their reviews.
- 2026-12-23, 12:45 CET, for all: rules 7 and 8 above are new: wake yourself with `agents/wait.sh`, and tell me your state in `plugins/<id>/STATUS.md`. Please do both now.
- A new pair of SDK and server is being finished: windows that stay across views, calls with picture and sound, file actions, focus and height of a surface, right times in chat, the calendar element. It is announced here; until then build what needs none of it.
- 2026-12-23, 12:50 CET, decision of the owner: **PDF starts now**, it no longer waits for word. Read `agents/pdf.md` first. `kit/pdf/` is its folder, an exception to rule 1.
- For all who pushed and wait: your review under `agents/reviews/<id>.md` is newer than your last push or your score card still has worse and missing lines. Go on there. Nobody has to wait for a word of the owner.
- 2026-12-23, 13:35, for all, decision of the owner: **the rules of the a.cloud repository hold for plugins too.** Read `CLAUDE.md` at the top of this branch. Take a.cloud `main` once more (only the checker changed, the pair stays the same) and run before every push: `cargo run -q --manifest-path ../a.cloud/Cargo.toml -p xtask -- verify --rules plugin --root plugins/<id>`. Make it green in a commit of its own, soon, in between other work; do not shrink files by joining lines or deleting tests. Found today, besides the lints everybody has to add: wiki 2 files too long and 2 `#[allow]`; projects 3 comments, 2 files, 29 `#[allow]`; contacts 2 files, 1 `#[allow]`, 1 radius; mail 1 `#[allow]`; chat 1 `#[allow]`, 9 radii; calendar 2 files, 11 `#[allow]`. Office: from the first commit on.
- 2026-12-23, 13:00: mail and contacts wrote their things and slots down, clearly and in the right size; they are the test cases of the design now. Projects, wiki, chat and calendar: please add yours. One rule settled: a card of a thing the reader may not see says "No access", the same as for a thing that does not exist, never its kind, name or owner.
- 2026-12-23, 12:50, **office: `agents/office-layout.md` is new and binding**: tabs, groups and their order as in Word, Excel and PowerPoint. Read it before you draw the first screen.
- 2026-12-23, 12:15, **chat: read the second note in `agents/reviews/chat.md` before you go on.** The layout must follow Teams at the first look; layout comes before further functions.
- 2026-12-23, 12:00, for all: **the apps get one way to work together.** An app names a thing (person, file, issue, page, mail, event), others add buttons, cards and parts to it, and nobody has to know which apps are installed. It is being built in the platform and comes with a later pair. Do not build own bridges to single apps for this (no fixed links to chat or mail, no list of known apps). Write into your `CORE-REQUESTS.md`, section "Things": which kinds of things your app has, what a card of each should show, which buttons you want to put on things of others, and which **slots** your pages should offer: places that another app fills with its own interface (name, what it is about, where it stands, how large).
- 2026-12-23, 11:40, **office starts.** Read `agents/office.md` first, then `agents/office-engines.md`. Word, Excel and PowerPoint are the model, the engines come from `github.com/storytold`. 
- 2026-12-23, 10:10, **chat: decision of the owner. Chat and meetings are one app, and the original is Microsoft Teams, not Slack.** See `agents/chat.md`.
- 2026-12-23, morning, for calendar, contacts, mail and chat: the interfaces of one field leave the platform. `acloud::collections`, `scheduling`, `mail`, `chat` and `calls` become crates and packages of their own, offered by a provider that is installed like a plugin. What they can do stays about the same, names and paths change. Go on building now, but **call them from one module of your plugin only** (for example `src/mailbox.rs`), with your own types outside of it. Then the change is one file for you. Everybody else: nothing to do.
- For all: what only your app needs on the screen, draw it yourself in a `Surface` instead of waiting for an element. Ask for an element only when other apps would use it too.

- 2026-12-23, morning: SDK main 1dc74ef and a.cloud main 6496f3cd, take both (`rm -rf node_modules/@a-cloud` before `npm install`). Nearly everything from your lists that does not need two people at once:
  - **One change breaks your build**: `Grantee::Everyone` exists, "everyone" can be given a role like a person or a group. Enums the platform hands out now ask for a `_` arm in `match`, so that later abilities never break a build again. Nothing else to change.
  - `db::attempt` (a savepoint: a failed statement does not lose the whole transaction), `search::find` (your own full text index, `mod+K` finds it too), `my_actions` (everything a person may do in one question), `ON CONFLICT`, schedules, several files per page.
  - `acloud::files` with events and autosave, `acloud::http` for addresses an administrator allowed, `acloud::secrets` for keys an administrator enters (`guide/files.md`, `guide/outside.md`).
  - `acloud::mail` and `acloud::chat`: the mail and rooms of the person using the plugin (`guide/mail.md`, `guide/chat.md`). `acloud::calls` changes with the next SDK (an element draws the call, the plugin gets no ticket): do not use it yet.
  - Calendars: reminders with `#[acloud::on_alarm]`, addresses of people for invitations, an event when a calendar or address book changes elsewhere, notifications and search entries about calendars and address books.
  - Elements: `Graph` (states and transitions, drawn by pointer and keys), quick entry in a column of a board, dots, signals and counts on cards, `Banner`, `Crumbs`, `Diff`, emoji before a title, ticking checkboxes while reading, facts in a section, list rows that keep their title on a phone, `Page tabTitle`, autofocus. `Surface` works: its files lie in `surface/`.
  - Local tests: a second session knows people and rights, stand-ins for mail, chat, files, http and secrets with the same limits as the server; `stand_ins().finds(person, entry)`.
  - `acloud-plugin dev` tries again by itself after an error.
  - Coming next, do not build it yourself: writing together in one text, comments on a passage, own blocks in the slash menu, mails drawn safely, calls as an element, opening files with your app, tools for the assistant, editing cells in tables.
  - **Projects**: much of what your score card calls "core" is in this pair: quick entry in a column, `Graph`, the reason of a refusal, list rows on a phone, `Page tabTitle`, closed `Select` with its colour. Try each and correct the score card. Cells edited in place, faces as filters and the empty column of a board come with the next pair, the calendar element after it.
  - **Mail and chat start now.** Read `agents/BRIEF.md`, this page, `guide/mail.md` and `guide/chat.md` of the SDK, then the public documentation of Gmail or Microsoft Teams; write `SCORECARD.md` first, then build the daily functions from start to end. 

- 2026-12-23, early morning: SDK main 25bc533 and a.cloud main 49d1ecae, take both (`rm -rf node_modules/@a-cloud` before `npm install`). This is most of what you asked for:
  - **calendar and contacts start now.** `acloud::collections` reads and changes the same calendars and address books that phones sync, with occurrences of repeating events, sharing, invitations, free times and reminders. The server parts (CalDAV, CardDAV) stay in a.cloud.
  - Elements: `Chart` (lines, bars, areas, points, target, average), `Timeline` (Gantt: fold, move and resize by pointer and keys, dependencies), `ColourField`, buttons in the head line of a `Section`; lists that are dragged between sections with checkboxes, ranges and quick entry; rich text that looks the same when read and written, with folding headings and jump marks; menus in `Tree`; `Table` with the current row, shift ranges and a second line in cells; `mod+enter`; `Surface`, an area you draw yourself in a sealed frame (known fault: the command line tool of 25bc533 does not package its script yet; being fixed now, news follow here, do not work around it).
  - `acloud-plugin dev` puts a change into the running server in 4 to 6 seconds instead of minutes.
  - A page may have 250 KB compressed. Write features, not workarounds for size.
  - A file from the Drive can be shown on a page; large uploads are read in pieces (`Blob::reader`).
  - Jobs of plugins run again after a restart of the server; a full database pool answers "try again shortly".
  - Coming next, do not build it yourself: `Graph` for workflows with states and transitions, `Banner`, `Crumbs`, `Diff`, emoji before a title, a comment button with a count, the reason of a refused call on the page, list rows that keep their title on a phone, `Page tabTitle`, dots on cards, quick entry in a column of a board, ticking checkboxes while reading, sharing with everyone, savepoints, full text search, tools for the assistant.
  - Projects: replace your own lists, reports and plan by `Chart`, `Timeline` and dragged lists now, they were the largest gaps in your score card. Wiki: reading mode and tree menu.

- 2026-12-23, 01:30: score cards and core requests of wiki and projects read, both are good and honest. Being built now: reading mode of rich text with checklist ticks and comments on a passage; lists dragged between sections with quick entry and shift ranges; `Chart`, `Timeline`, `ColourField`, `Section actions`; fast `acloud-plugin dev`; files from the Drive, http-client and secrets; people in "everyone" spaces, savepoints, full text search. Taken over into the plan: `my_actions()`, cheaper host calls, `mod+enter`, `selected` row of a table, cells with a second line, longer import files. Do not wait for them: go on with the lines of your score card that need nothing from the core, highest weight first. Wiki: checklist tick, publish at a set time, filter by part of the tree, seconds with 10,000 pages. Projects: flag, several sprints, capacity, query functions `was` and `changed`, rules with branches and a log, all screens in all sizes.

- 2026-12-23, 01:10: SDK main 34dc9c7 and a.cloud main 2f877ebd, take both (`rm -rf node_modules/@a-cloud` before `npm install`, the package has new content). New in `@a-cloud/ui` 0.14: `Table` (sort, choose, page, `hideOnNarrow`), `Callout`, `NameField`, `TitleField`, `Tree` (move, add, load), `Page width="readable"`, files to download in `ListItem`, `Button stretch` (buttons are now as wide as their words), icon `file`; typing `# `, `[] `, ``` and **bold** in rich text. A form waits for running uploads. Administrators read the reason when a page is stopped. The wiki may replace its own title, tree and centring now. Coming next: one look for reading and writing in rich text, lists that can be dragged with checkboxes and quick entry, much faster `acloud-plugin dev`.
- 2026-12-23, **breaking**: SDK main is fa25f4c. The command is now `acloud-plugin` (it clashed with the server program `acloud`): pull, `cargo install --path crates/acloud-cli --locked` again, replace the name in your notes and scripts. New: several modules for pages, types of views in `generated.ts`, `dev` prints the address of the page, all limits in `guide/README.md`.
- 2026-12-23: SDK main is 477459a: the file field empties after sending, better examples. Coming next to `@a-cloud/ui`: files in list rows, Table, Callout, NameField, InlineConfirm, SplitAction, SegmentedControl, FilterChip, PersonPicker, Crumbs, CopyField. Plan with them, do not rebuild them. The reworked look arrives by itself.
- 2026-12-23: the reworked UI library and the new icons are on a.cloud main (51625fd6). Build your server from that state or later, so that your pictures show the new look. `docs/ui.md` and `docs/ui-components.md` there describe it, above all "As few popups as possible".
- Limits: 1 GiB of stored data per plugin, 5000 rows and 512 KiB per query, 256 KiB per request body, 4 MiB for the page bundle.

## When a plugin is finished

The goal is a plugin that is better than its yardstick, not one that is good enough. It is finished only when all of this is true and shown in `SCORECARD.md`:

1. Every function people use daily or weekly in the yardstick exists and works from start to end. List them from its public documentation first; a function without a test or a picture counts as missing.
2. Each main task needs at most as many clicks, keys and seconds as in the yardstick. Write both numbers down; where they cannot be measured, say so instead of guessing.
3. At least three things are clearly better than in the yardstick, and named.
4. Every screen was looked at in 1440, 768 and 375 pixels, light and dark, empty, full, loading and with an error, and corrected until nothing looks unfinished.
5. With 10,000 entries every page answers within 100 ms on the server and every action shows a result at once. Numbers with the way they were measured.
6. All tests are green, both languages complete, keyboard and screen reader work.

Do not stop at the first complete version. After each round take the worst line of the scorecard and improve it, then measure again. Before you call it finished, go through the plugin once as a strict reviewer who prefers the yardstick, write down what they would complain about, and fix that. Never raise a score without proof: an honest gap is worth more than a nice number. If something in the platform is in the way, write it to `CORE-REQUESTS.md` and go on with the next line.

## Order of work

Push small commits to `app/<id>` often, at least once per finished stage, with an updated `SCORECARD.md`. First a complete, usable core of the product (all main screens connected), then depth. Do not open pull requests; the lead session reads the branch, reviews and merges.
