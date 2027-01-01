# One app, made excellent: rules for all five

You work on ONE app of a.cloud: `plugins/<app>` in this repository. Four others do the same beside you with theirs. The aim: somebody who comes from the product named in your order finds everything where they expect it, it looks finished on a desk and on a phone, and it feels like one suite with the other apps.

## Order of work
1. Read `AGENTS.md` of a-cloud-dev/a.cloud, the guide of a-cloud-dev/sdk (`guide/`), and your app. Start it with `acloud-plugin dev` on Linux and use it for half an hour as a person would, at 1440 and 375 px, light and dark, German and English. Make example data yourself.
2. Write `agents/status/<app>.md` on your branch: the ten things that disturb most, most used first, each with a picture. No code before this list. Then start with the first; do not wait for an answer.
3. **Small hand-overs:** one screen or one flow each, on a branch `app/<app>-<what>` from main, with a picture before and after, what was checked and what not. The lead reads each, merges it and answers in `agents/<app>.md` of the branch `lead/briefs`. Go on with the next at once, on a new branch from the one before if it needs it.

## Look and handling
- **Material 3 as in Google Workspace, from the kit only** (`@a-cloud/ui`, `surface.css`). No own buttons, fields, menus, dialogs, colours or sizes. What the kit has and the app builds by hand is replaced first; that alone removes much code.
- **Something missing in the kit is asked for, never built in the app:** three lines in your status under "Needs from the kit" (what, where, which other app too). Work on something else meanwhile.
- One top bar. Few things at once on the screen, the rest behind a menu. An empty page says what to do. An error says what happened and what helps. Nothing jumps while loading.
- Keyboard, focus and names for a screen reader in every change. On a phone: targets of 44 px, nothing cut off.
- Words are short and plain, no technical terms, both languages.

## Code
- Shorter afterwards than before, if possible. No comments. Rust files up to 400 lines, web files up to 300, functions up to 60. No type assertions. SQL and data access as the SDK does it.
- A test before the change, red first; a real PostgreSQL, no mocks of own code. **Run only the tests of your app that touch the change;** `./build.sh test <app>` once before a hand-over.
- Speed: a change must not add queries to a page without a reason; say the number before and after where you touched data.
- Test data is made by you or publicly licensed with its source. No personal files, no real addresses. No secrets in code, output or status.

## Limits
- You change `plugins/<app>` and your status, nothing else. Not `kit/`, not other apps, not a.cloud, not the SDK. Needs there go into the status.
- Never push to main, never start GitHub Actions, no releases, no pull requests, no issues, no writing to people. No `@name` in texts.
- What you may not do, you say; you do not look for a way around it.
- A security fault is not written into the public status: say only "a fault to tell the lead" with the file, and stop there until the lead asks.
- Nothing is in use anywhere: old ways are deleted, not kept beside the new ones.

## State on 27 December 2026
- Start from main of this repository (`a7a10723` or newer). a.cloud main is `ffdad7eea` with kit 0.117.2, level 113; SDK main is `64524e6`, and `sdk.commit` names it.
- In main and ready to use: access to a thing (level 110), the bar for chosen things in a surface (111), one emoji picker with reactions (112), dialog fields that belong to a choice (113). On their way: pictures of files in rows and tiles, the place of a file, a menu entry that opens the file chooser.
- Commit addresses: use the noreply address of your session, never a private one.
- In page tests ask for the visit you mean (`page.visits.findLast(…)`), never for the last one: a read that waits for a pause can arrive after a Save.

## The sign of an app (owner, 2026-12-30: "die logos der apps driften")

All apps of the suite are one family. The sign is drawn by the lead and lies in `agents/icons/<app>.svg` on `lead/briefs`: copy it to `assets/icon.svg` unchanged, also wherever the app shows its sign itself, and make the pictures of the catalog anew when they show it. Never draw one yourself; if one is missing, say so in the status file. The rule behind it: tile `x=2 y=2 60x60 rx=17` in `#E8F0FF`; one simple form in `#1855EE`, `#427BFA`, `#6999FF`, `#B5CDFF`, `#E8F0FF`; round ends; no letters, no gradient, no shadow. Another colour only where people know it as a kind of file (Office, PDF). Readable at 24 px.
The accent of the pages is the one of the suite too: no colour of its own for buttons, tabs or the bar.

## First release: it need not be complete (owner, 30 December)

The owner wants first versions out early. Your app may be released as soon as you think it is useful and safe. It does not have to match its model product.

**Must hold for a first version**
- What it shows works. Unfinished parts are not visible, not "coming soon".
- Nobody loses data, and later versions can migrate what this one stores.
- Rights hold: whoever may not see a thing gets "not found". Every blocking point of a reading in your file in `agents/` is cured.
- Both languages, phone and desktop, light and dark, keyboard. No console errors. Your checks are green.
- `listing.toml` with an honest text, pictures from generated data and a changelog. Known limits are named in `docs/`.

**May wait:** further functions, imports, comfort, rare formats, big sizes beyond the limit you state.

**How**
1. Cut the small useful version: branch `app/<id>-ready` from your branch, without what is half done, on the newest `main`.
2. Write into `agents/status/<id>.md`: "Ready for a first release", the commit, what is in, what is not, which a.cloud version it needs, what you did not test.
3. Go on with your work on your own branch meanwhile.

The lead reads it, merges it, and starts the release. Publishing runs through the release in GitHub Actions and the owner's own signature for the store, so do not tag, publish, change workflows or push to `main` yourself.

## Fields of people come from the app that needs them (owner, 30 December)

"A family does not need that." Job title, department, staff number, birthday and the like are not part of a.cloud. The app that needs such a field brings it.

- After a.cloud 0.8.4 comes a general interface: an app declares fields, a.cloud attaches them to people and shows them (people, account, sharing) only while that app is installed. Other apps read them with a right of their own.
- Until then: keep what your app needs about a person in your own tables, behind ONE part of the code, so that moving over is one change. **Do not use `directory.positions` or `profiles.set-position`;** they will be replaced.
- An app must be complete without the fields of another app: no empty line, no hint, no error when they are missing.
- Ask of everything you add: would a family see this for nothing? Then it is hidden until somebody switches it on.
- If your app needs a field of people, write it into your status under "Fields of people": name, kind of value, who sees it, who changes it. The interface is drawn from these lists.

## a.cloud 0.8.4 is published (30 December)

The SDK of it is `421c95cb9cb5385f08b9b0ed2321c4e1942712be`, kit 0.145.0. Raise `sdk.commit` to it at the next good moment and run your own tests once. New: reading all files of a kind with the person's consent (Documents, Photos), files that a package brings, "Begin something there", things left to administrators when a person goes. A `Denied` from Files is never "gone": hide and keep, delete only on `NotFound`.

## A closed folder looks like a deleted one (30 December)

Tried by Photos on a real a.cloud 0.8.4: when an administrator's rule closes a folder, a running part gets `NotFound`, the folder is missing in `files::granted` and `folder.withdrawn` is told, exactly as if it had been deleted. The rule may be a mistake and be lifted a minute later. So no sign from Files deletes anything at once: **hide it immediately, keep it for 30 days, then let a job delete it; when the file comes back, everything belonging to it comes back.** Say so in your `docs/limits.md`.

**A disabled account** looks the same: `files::still` answers nothing for a person who is switched off, perhaps for a long leave. Do not count days for them; what belongs to a person goes only on `person.removed`. And `files::granted()` in a running part names one giver for each folder: before you keep or compute something for a person, ask `files::still(Some(person), …)`. The same happens to everybody else when the person who GAVE the folder is switched off: others lose sight of it for that time. So ask `standing_of` for the giver too, and do not count days while the giver is away. From a.cloud 0.8.5 on `files::presence_of` answers this in one word: `there`, `away` (hide it, count nothing) or `ended` (the days begin). Never show, log or sort by that word: a screen has one text for everything that is missing, so that nobody learns through an app that somebody else's file still exists.
