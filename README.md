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
- Release Please collects pending plugin changes in one release PR. Each affected plugin gets its own version in `plugin.toml` and its own `CHANGELOG.md` entry.
- Merging the release PR creates a tag `<id>-v<version>` and a GitHub Release for each included plugin. The workflow packages only the paths returned by Release Please.
- The bootstrap commit marks the last published plugin before the SDK migration. Keep the version manifest in sync through release PRs.

## Local Validation

```bash
python3 -m unittest discover -s tools -p 'test_*.py'
python3 tools/plugin_ci.py --base $(git rev-list --max-parents=0 HEAD) --output /tmp/plugin-releases --smoke
```
