export type Item = { tag: number; from: number; start: number; end: number }

export const hexOf = (bytes: Uint8Array): string => [...bytes].map((byte) => byte.toString(16).padStart(2, '0')).join('')

export function itemsOf(bytes: Uint8Array, start: number, end: number): Item[] {
  const items: Item[] = []
  for (let from = start; from + 2 <= end; ) {
    const [tag = 0, short = 0] = bytes.subarray(from, from + 2)
    const wide = short > 128 ? short - 128 : 0
    if (short === 128 || wide > 4) return items
    const length = wide ? bytes.subarray(from + 2, from + 2 + wide).reduce((sum, byte) => sum * 256 + byte, 0) : short
    const inner = from + 2 + wide
    if (inner + length > end) return items
    items.push({ tag, from, start: inner, end: inner + length })
    from = inner + length
  }
  return items
}

export type Message = { outer: Item[]; certificate: Item[]; method: Item | undefined; told: Item | undefined; scheme: Item | undefined; value: Item | undefined }

export function messageOf(bytes: Uint8Array): Message | null {
  const inside = (item: Item | undefined) => (item ? itemsOf(bytes, item.start, item.end) : [])
  const same = (one: Item | undefined, other: Item | undefined) => one && other && hexOf(bytes.subarray(one.from, one.end)) === hexOf(bytes.subarray(other.from, other.end))
  const [whole] = itemsOf(bytes, 0, bytes.length)
  const outer = inside(inside(inside(whole)[1])[0])
  const [signer] = inside(outer.findLast(({ tag }) => tag === 0x31))
  const [, name, method, ...rest] = inside(signer)
  const [issuer, serial] = inside(name)
  const told = rest[0]?.tag === 0xa0 ? rest.shift() : undefined
  for (const held of inside(outer.find(({ tag }) => tag === 0xa0))) {
    const certificate = inside(inside(held)[0]).filter(({ tag }) => tag !== 0xa0)
    if (same(certificate[0], serial) && same(certificate[2], issuer)) return { outer, certificate, method, told, scheme: rest[0], value: rest[1] }
  }
  return null
}
