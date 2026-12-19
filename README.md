# a.cloud Plugins

Official first-party plugins monorepo for [a.cloud](https://github.com/a-cloud-dev/a.cloud). Each plugin lives in `plugins/<id>/` with its own manifest, icon, screenshots, demo video, README, standalone smoke tests and **independent Semantic Versioning**.

## First-Party Native Suite Plugins

| Plugin | Version | Category | Description |
| --- | --- | --- | --- |
| [Projects](plugins/projects/README.md) | `1.0.0` | `engineering` | Boards, sprints, roadmaps, reports and plugin-extensible automations |
| [Wiki](plugins/wiki/README.md) | `1.0.0` | `knowledge` | Spaces, collaborative rich pages, version history, comments and AI export |

## Independent Semantic Versioning

Every plugin is versioned independently via [Release Please](https://github.com/googleapis/release-please):

- PR titles follow Conventional Commits (`feat(projects): ...`, `fix(wiki): ...`).
- Pushing changes under `plugins/<id>/` opens an independent Release PR for that plugin (`chore(main): release <id> <version>`), bumping `plugins/<id>/plugin.toml` and updating `plugins/<id>/CHANGELOG.md`.
- Merging a plugin's Release PR creates the tag `<id>-v<version>`, publishes a GitHub Release with reproducible `.tar.gz` + `.sha256` archives, and lets `a.cloud` pin the exact commit in `plugins/native.lock`.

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
