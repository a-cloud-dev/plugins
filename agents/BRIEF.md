# Brief for one plugin agent (Opus, cloud, one plugin each)

Repository `a-cloud-dev/plugins`, branch `app/<id>`, only the folder `plugins/<id>/`. No pull requests, the lead session merges. The rules in `agents/GO.md` hold.

**Goal.** Rebuild <App> as a plugin for a.cloud with the SDK (`a-cloud-dev/sdk`, read `guide/` completely first). Someone who knows <yardstick> works in it at once: same places, same order, same shortcuts, same behaviour. It must be as good as the former built-in app or better.

**Sources, in this order**
1. `originals/<id>` on the branch `originals`: the former app. Take over its interface and its functions. Its code is ours, reuse what fits the SDK.
2. The public documentation of <yardstick> for functions and flows. No foreign logos, icons, texts, pictures or code.
3. `@a-cloud/ui` for every element. Nothing hand-made. A missing element or a missing core function is reported, not worked around.

**Order of work**
1. Score card `plugins/<id>/SCORECARD.md`: every function and flow of <yardstick>, the real product, with weight, state and proof.
2. Data model and handlers with tests, then the main screen, then the rest by weight.
3. Loop: open the plugin in a real a.cloud (`acloud-plugin dev` with a program built from a.cloud `main`), do the ten most frequent tasks of a user, take pictures at 1440, 768 and 375 pixels in light and dark, compare, fix the weakest point, raise the score. Stop when nothing important is left.

**Done means**
- Every function of the former app works; the score card shows what of <yardstick> is missing and why.
- `acloud-plugin check`, `acloud-plugin test`, `acloud-plugin build` green; real PostgreSQL, no mocks of our own code; foreign users and revoked rights are tested.
- First view under 1 s and every action under 100 ms on the server with 10,000 records, measured; the numbers stand in the pull request.
- Keyboard use, English and German texts, empty, loading and error states.
- Own logo in the style of the others, store texts and pictures in the plugin folder, invented data only.
- Old code of this plugin deleted, no second version beside the new one.

**Rules**
- No code comments. Files up to 400 lines, functions up to 50. No `m3`/`m4` names.
- No GitHub Actions: do not enable, start or change a workflow.
- No real personal data, no secrets.
- Limits: 512 KiB / 5000 rows per query, 256 KiB request body, 1 GiB stored, 4 MiB page bundle, 16 MiB package. Load page by page.
- Missing core function: `plugins/<id>/CORE-REQUESTS.md` with what, why and the interface you would like, then go on with something else.

## Reading the other repositories

`a-cloud-dev/sdk` and `a-cloud-dev/a.cloud` are public and you only read them: `git clone https://github.com/a-cloud-dev/sdk` and the same for `a.cloud`, beside this repository. You never push to them, so there is nothing to add to the session. If the clone is refused, say so in one line and stop; do not look for a way around it.

## Start and messages

`agents/GO.md` on the branch `originals` of this repository says which plugins may start and what is ready. Nothing starts before the id of the plugin stands there. Read the file again before each new stage: news about the core, the SDK and the UI library are written there. Questions and missing core functions go into `CORE-REQUESTS.md` on your branch, they are read regularly.

| Plugin | Yardstick | Notes |
| --- | --- | --- |
| wiki | Confluence | |
| projects | Jira | plan `projects-jira.md`; continue branch `platform2/projects` |
| calendar | Google Calendar | server stays CalDAV in the core: needs its interface |
| contacts | Google Contacts | server stays CardDAV in the core: needs its interface |
| mail | Gmail | the mail server stays native, use `acloud::mail` |
| chat (with meetings and calls) | Microsoft Teams, see `agents/chat.md` | use `acloud::chat`; calls come as the element `CallRoom` |
| office | Microsoft Word, Excel, PowerPoint | one suite plugin; layout and flows as in Microsoft Office; needs files, drawing surface, large assets, live channel |
| pdf | Adobe Acrobat | needs files, drawing surface, large assets |

