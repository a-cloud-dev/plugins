# A new app: what holds for every one

a.cloud (github.com/a-cloud-dev/a.cloud) is a self-hosted cloud. Its apps live in `a-cloud-dev/plugins` (this repository) and are written against `a-cloud-dev/sdk`: a Rust server part compiled to a WebAssembly component, pages with the kit `@a-cloud/ui`, and "surfaces" (sandboxed frames), with files, search, jobs, live updates, notices, rights and tools for assistants from the platform. No application logic goes into the core; a completely new field must be possible as an app alone. A lead session on the owner's Mac reviews, merges to `main` and publishes; you build on your own branch. Other agents work on other apps: change only your own folder.

## Before building
1. Read `README.md` here, `agents/suite.md` (what makes an app finished), `AGENTS.md` of `a-cloud-dev/a.cloud`, the whole `guide/` of `a-cloud-dev/sdk` at the commit in `sdk.commit`, and the apps named in your order as examples. a.cloud 0.8.3 is published (ghcr.io/a-cloud-dev/a.cloud and a.cloud-db).
2. Read the public help pages of the product you are measured against. Look at how it WORKS. Copy no code, words, icons or pictures.
3. Write `agents/status/<app>.md` on your branch: what people do most, in order; the table of functions (`suite.md`); the design on one page with its tables, rights and screens; what you need from the core and the kit. Push it, then go on without waiting. The lead answers in `agents/<app>.md` on `lead/briefs`: look there after every push.

## Rules
- Whoever may not see a thing must not learn anything of it: not by lists, counts, search, notices, cards or error messages; the answer is "not found". Rights are checked on the server for every request and live event. Each of these gets a test. No contents in logs.
- What comes from people, files or other apps is untrusted: limits on size, number and time; never insert it as HTML.
- Change only `plugins/<app>` (plus its line in the README table, `release-please-config.json`, `.release-please-manifest.json` and `build.sh`, as one commit of its own at the end of step 1) and your status file. What is missing goes there under "Needs from the core" / "Needs from the kit": what, why, the smallest general form. Never a special way for this app; work on something else meanwhile.
- Interface only from the kit; look and handling like the other apps of the suite, one top bar, German and English, light and dark, 1440 and 390 px, usable with the keyboard and a screen reader. Short plain words, no technical terms. Undo instead of questions; only what cannot be undone asks first.
- Mark what belongs to a person for the day they are gone (`#[person(goes|stays)]`), and hand over what others use.
- Proven libraries before own code; crates.io and npm are fine. Every licence must fit this repository and be listed as the guide says.
- No code comments. Rust files up to 400 lines, web files up to 300, functions up to 60, no type assertions, SQL as the SDK does it. Tests first, against a real PostgreSQL, no mocks of our own code, no tests that measure time. Run only the tests you need while building.
- Large built files do not go into git: fetch or build them from pinned sources with checksums. The package stays small; tell the lead before anything over 5 MB.
- Test data is made up or publicly licensed with its source. No personal data, no secrets.
- Push only to your branch `app/<app>`, in small commits (`feat(<app>): …`). Never to `main`, never start GitHub Actions, no releases, pull requests, issues, or writing to people. A security fault in the platform is not written into the public status: say only "a fault to tell the lead" and the file.
- What you could not check, you say. No claims about speed or quality without numbers.

## Hand-over
After each step: push, update the status with pictures of the running app (made-up content), what was checked, what not, what comes next. Then go on.
