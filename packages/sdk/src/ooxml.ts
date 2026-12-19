import { strFromU8, strToU8, unzipSync, zipSync, type Zippable } from 'fflate'

export type ZipEntries = Record<string, Uint8Array>

export function unpackZip(bytes: Uint8Array): ZipEntries {
  if (bytes.byteLength === 0) return {}
  return unzipSync(bytes)
}

export function packZip(entries: ZipEntries): Uint8Array {
  const input: Zippable = {}
  for (const [name, data] of Object.entries(entries)) {
    input[name] = [data, { level: 6 }]
  }
  return zipSync(input)
}

export function readZipText(entries: ZipEntries, path: string): string | null {
  const data = entries[path]
  return data ? strFromU8(data) : null
}

export function writeZipText(entries: ZipEntries, path: string, content: string): ZipEntries {
  return {
    ...entries,
    [path]: strToU8(content),
  }
}

export function escapeXml(text: string): string {
  return text
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&apos;')
}

export function parseXml(xml: string): Document {
  return new DOMParser().parseFromString(xml, 'application/xml')
}
