# a.cloud plugins

This monorepo is the home for first-party a.cloud plugins. Each plugin will have its own version, tests and release notes.

**Current status** · The first plugins are still being developed in [a.cloud](https://github.com/HenrySchwerdt/a.cloud). See [the SDK and example plugins](https://github.com/HenrySchwerdt/a.cloud/pull/32) for Forms, GitHub for Projects and Paperless-ngx. No packages are published from this repository yet.

## Adding a plugin

Use one directory per plugin under `plugins/<id>/`. Keep the manifest, source, assets, tests and a short setup guide together. Use the same ID in the directory name and `plugin.toml` so that changing a store category leaves paths intact.

Document the permissions the plugin requests, the data it reads or writes and any services it contacts. Include an example configuration with placeholders for secrets.

## Releases

A change to one plugin should only require a release of that plugin. The planned release flow builds a versioned `.acpkg` and submits its metadata to the [registry](https://github.com/a-cloud-dev/registry). [Workspace templates](https://github.com/a-cloud-dev/workspaces) can then reference the plugin by ID.
