# Paperless-ngx for a.cloud

**Prototype status:** the bundled WASM returns a fixed example document result. The manifest exercises an inspector and network zone policy; this source does not fetch or import documents from Paperless-ngx.

## Declared integration surfaces

- **Drive OCR Inspector (`files.inspector`)** — Inspect extracted OCR text, correspondents, tags, and invoice metadata right inside the Files inspector.
- **Archive Dashboard (`app.main`)** — Browse recent archived documents at `/apps/paperless-ngx` with automatic network-zone enforcement (`vpn` by default).
- **AI Tool (`find_invoice`)** — Ask the a.cloud AI to look up invoices by correspondent, amount, or keyword across your Paperless-ngx archive.
- **Scoped Access** — Uses encrypted vault secrets for your API token and restricts outbound HTTP strictly to your configured `base_url`.

## Configuration

| Field | Required | Description |
| --- | --- | --- |
| `base_url` | Yes | Base URL of your Paperless-ngx instance (for example `https://paperless.internal`) |
| `api_token` | Yes | Paperless-ngx API token (stored sealed in the a.cloud vault) |
| `inbox_folder` | No | Optional a.cloud Drive folder mounted as your Paperless inbox |
