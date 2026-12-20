# a.cloud Plugins

Official first-party plugins monorepo for [a.cloud](https://github.com/a-cloud-dev/a.cloud). Each plugin lives in `plugins/<id>/` with its own manifest, icon, screenshots, demo video, README, standalone smoke tests and **independent Semantic Versioning**.

## First-Party Native Suite Plugins

| Plugin | Version | Category | Description |
| --- | --- | --- | --- |
| [Projects](plugins/projects/README.md) | `1.0.0` | `engineering` | Boards, sprints, roadmaps, reports and plugin-extensible automations |
| [Wiki](plugins/wiki/README.md) | `1.0.0` | `knowledge` | Spaces, collaborative rich pages, version history, comments and AI export |

Open Wiki at `/wiki` and Projects at `/projects`. Their original React pages and Rust handlers live in each plugin's `src/` directory. The host assembler reads `native.toml`. The separate `plugin.toml` describes the installable WASM edition. Existing collections remain at `/apps/wiki/collections` and `/apps/projects/collections` when those plugins are enabled. Switching the default workspace does not migrate data.

## Building plugin interfaces

Run `npm ci` once. The SDK imports the pinned a.cloud controls, typography and theme from the host repository. For a local checkout, use `ACLOUD_CORE=../a.cloud npm ci` with the pinned commit available. Subsequent builds reuse the checkout in `.core-ui`.

Import controls from `@acloud/plugin-sdk` and styles from `@acloud/plugin-sdk/styles.css`. Add missing controls to the host UI first. Keep plugin CSS for document content and layout. Run `npm run check:ui` to catch custom form controls and unapproved UI libraries. Build a single editor with `npm run build -w @acloud/plugin-tex`.

| Editor | Preview |
| --- | --- |
| [TeX](plugins/tex/README.md) | [Source and compiled PDF](plugins/tex/docs/editor.png) |
| [References](plugins/references/README.md) | [Bibliography](plugins/references/docs/editor.png) |
| [Graphviz Diagrams](plugins/diagrams/README.md) | [Diagram preview](plugins/diagrams/docs/editor.png) |
| [Markdown Pro](plugins/markdown-pro/README.md) | [Editor](plugins/markdown-pro/docs/workspace.png) |

## Independent Semantic Versioning

Every plugin is versioned independently via [Release Please](https://github.com/googleapis/release-please):

- PR titles follow Conventional Commits (`feat(projects): ...`, `fix(wiki): ...`).
- Release Please collects pending plugin changes in one release PR. Each affected plugin gets its own version in `plugin.toml` and its own `CHANGELOG.md` entry.
- Merging the release PR creates a tag `<id>-v<version>` and a GitHub Release for each included plugin. The workflow packages only the paths returned by Release Please.
- The bootstrap commit marks the last published plugin before the SDK migration. Keep the version manifest in sync through release PRs.

## Local Validation

```bash
python3 -m unittest discover -s tools -p 'test_*.py'
python3 tools/plugin_ci.py --base $(git rev-list --max-parents=0 HEAD) --output /tmp/plugin-releases --smoke
```

## Research editors

Open a matching file in Drive after installing its editor.

| Editor | Formats | Workflow |
| --- | --- | --- |
| [TeX](plugins/tex/README.md) | .tex, .ltx | Write with a section outline and local math preview. Confirm before handing a single source file to Overleaf. |
| [References](plugins/references/README.md) | .bib | Search a bibliography, edit entries and copy a citation into TeX. |
| [Graphviz Diagrams](plugins/diagrams/README.md) | .dot, .gv | Try five graph layouts and download a PNG for a paper or slide. |

The SDK reports supported exports through `file.exportFormat`. Overleaf and PNG actions require an updated host. The iframe requests an export and the host asks for confirmation. The iframe cannot choose a remote URL. Save failures keep edits pending, including changes made during an earlier save.

Run `npm ci`, install Chromium with `npx playwright install chromium`, then run `npm run test:editors`. Add `--screenshots` to the browser script to refresh the store images with generated sample documents.
