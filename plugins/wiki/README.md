# Wiki

![Wiki icon](assets/icon.svg)

A calm, fast knowledge base built natively into **a.cloud**. Organize documentation into spaces and nested page trees, draft privately before publishing, compare versions line-by-line and keep team discussions right next to the content.

![Wiki space and page tree in a.cloud](docs/wiki.webp)

> **Interactive preview:** Watch the Wiki walkthrough in [`docs/demo.mp4`](docs/demo.mp4) (also playable directly inside the a.cloud Plugin Store).

## Highlights

- **Spaces & Nested Trees** — structure handbooks, engineering RFCs, onboarding guides and project docs with drag-and-drop hierarchies.
- **Rich Collaborative Editor** — slash commands, callouts, tables, code blocks, cover images, templates and private drafts with explicit publish snapshots.
- **Version History & Diffs** — inspect every published revision, diff changes line-by-line and restore earlier versions safely.
- **Comments, Mentions & Watchers** — discuss sections inline, react to updates and subscribe to page or space changes.
- **Granular Access Control** — space roles plus per-page view/edit restrictions enforced at both API and full-text search layers.

## Suite Integration

| Connected App | How Wiki integrates |
| --- | --- |
| **Global Search** | Full-text (German & English stemming) and optional semantic vector search strictly filtered by page permissions. |
| **AI Assistant** | Search spaces (`list_wiki_spaces`) and save AI-generated tables, analyses or diagrams as a Wiki page with 1 click (`export_wiki_page`). |
| **Projects** | Reference Wiki specs from issues and link epics directly to architecture docs. |
| **Files & Connect** | Embed attachments, export pages to PDF/Markdown and share pages into Chat or Mail via Connect. |

## Gallery

### Rich Editor & Templates

![Wiki rich editor](docs/editor.webp)

### Instant & Semantic Search

![Global search including Wiki pages](docs/search.webp)

## Security, Permissions & Network Zones

- Every page, draft, attachment and revision stays on your self-hosted a.cloud instance.
- Space grants and page restrictions are enforced identically across web navigation, global search and AI tool calls.
- Administrators can bind Wiki to internal `vpn` zones in `/admin/network` so internal documentation never leaks onto clearweb.
