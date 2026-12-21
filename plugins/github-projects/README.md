# GitHub for a.cloud Projects

**Prototype status:** the bundled WASM returns fixed example PR and CI data. The manifest exercises Projects contributions and webhook routing; this source does not implement a real GitHub fetch, synchronization, or persistent link storage.

## Declared integration surfaces

- **Issue Development Sidebar (`projects.issue.sidebar`)** — See linked PRs, review approvals, and CI status badges directly on every Projects issue.
- **GitHub Sync App (`app.main`)** — Monitor repository sync status and webhook deliveries at `/apps/github-projects`.
- **Automation & Webhooks** — Receives signed GitHub webhooks at `/plugins/github-projects/webhooks/github` and triggers `pr.merged` / `ci.failed` rules.
- **AI Tool (`pr_status`)** — Query linked pull request review and CI status for any issue key from the a.cloud AI companion.

## Configuration

| Field | Required | Description |
| --- | --- | --- |
| `org` | Yes | GitHub organization or owner slug |
| `token` | Yes | Scoped GitHub personal access token (stored sealed in the vault) |
| `webhook_secret` | No | HMAC secret used to verify incoming GitHub webhooks |
