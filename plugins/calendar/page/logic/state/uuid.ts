const DASHES = [8, 12, 16, 20]

export function uuid(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(16))
  const marked = Array.from(bytes, (byte, at) => (at === 6 ? (byte & 0x0f) | 0x40 : at === 8 ? (byte & 0x3f) | 0x80 : byte))
  const hex = marked.map((byte) => byte.toString(16).padStart(2, '0')).join('')
  return [0, ...DASHES].map((from, at) => hex.slice(from, DASHES[at])).join('-')
}
