export type Signed = { name: string | null; issuer: string | null; at: string | null; reason: string | null; place: string | null; stamp: boolean; kind: 'whole' | 'later' | 'odd' }

type Item = { tag: number; from: number; start: number; end: number }

const RANGE = /\/ByteRange\s*\[\s*(\d{1,10})\s+(\d{1,10})\s+(\d{1,10})\s+(\d{1,10})\s*\]/g
const NAMES = { common: '550403', organisation: '55040a' }
const MOST = 100
const NEAR = 20_000

const latin = (bytes: Uint8Array): string => new TextDecoder('latin1').decode(bytes)
const hexOf = (bytes: Uint8Array): string => [...bytes].map((byte) => byte.toString(16).padStart(2, '0')).join('')
const codes = (text: string): Uint8Array => Uint8Array.from(text, (sign) => sign.charCodeAt(0))

function unhex(text: string): Uint8Array {
  const clean = text.replace(/[^0-9a-f]/gi, '')
  return Uint8Array.from({ length: Math.ceil(clean.length / 2) }, (_, at) => parseInt(clean.slice(at * 2, at * 2 + 2).padEnd(2, '0'), 16))
}

function wordsOf(raw: string): string | null {
  const bytes = codes(raw)
  const [first, second, third] = bytes
  const kind = first === 0xfe && second === 0xff ? 'utf-16be' : first === 0xef && second === 0xbb && third === 0xbf ? 'utf-8' : 'latin1'
  return new TextDecoder(kind).decode(bytes).trim() || null
}

const ESCAPED: Record<string, string> = { n: '\n', r: '\r', t: '\t', b: '\b', f: '\f' }

function literal(text: string, from: number): { value: string; end: number } {
  let value = ''
  let depth = 1
  for (let at = from; at < text.length; at++) {
    const sign = text.charAt(at)
    if (sign === '\\') {
      const octal = /^[0-7]{1,3}/.exec(text.slice(at + 1, at + 4))?.[0]
      const next = text.charAt(at + 1)
      value += octal ? String.fromCharCode(parseInt(octal, 8) & 255) : next === '\n' || next === '\r' ? '' : (ESCAPED[next] ?? next)
      at += octal ? octal.length : 1
      continue
    }
    depth += sign === '(' ? 1 : sign === ')' ? -1 : 0
    if (depth === 0) return { value, end: at + 1 }
    value += sign
  }
  return { value, end: text.length }
}

function entries(text: string): Map<string, string> {
  const held = new Map<string, string>()
  let [key, depth, at] = ['', 0, 0]
  const keep = (value: string) => {
    if (depth === 1 && key && !held.has(key)) held.set(key, value)
    key = ''
  }
  while (at < text.length) {
    const sign = text.charAt(at)
    const pair = text.slice(at, at + 2)
    if (pair === '<<' || pair === '>>') {
      depth += pair === '<<' ? 1 : -1
      if (depth === 0) return held
      key = ''
      at += 2
    } else if (sign === '(') {
      const { value, end } = literal(text, at + 1)
      keep(value)
      at = end
    } else if (sign === '<') {
      const end = (text.indexOf('>', at) + 1 || text.length + 1) - 1
      keep(String.fromCharCode(...unhex(text.slice(at, end)).slice(0, NEAR)))
      at = end + 1
    } else if (sign === '/') {
      const name = /^\/[^\s/<>[\]()%]*/.exec(text.slice(at, at + 200))?.[0] ?? '/'
      if (key) keep(name)
      else key = name
      at += name.length
    } else at++
  }
  return held
}

function itemsOf(bytes: Uint8Array, start: number, end: number): Item[] {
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

function named(bytes: Uint8Array, name: Item | undefined): string | null {
  const parts = new Map<string, string>()
  for (const set of name ? itemsOf(bytes, name.start, name.end) : [])
    for (const pair of itemsOf(bytes, set.start, set.end)) {
      const [kind, value] = itemsOf(bytes, pair.start, pair.end)
      if (kind && value) parts.set(hexOf(bytes.subarray(kind.start, kind.end)), new TextDecoder(value.tag === 0x1e ? 'utf-16be' : value.tag === 0x0c ? 'utf-8' : 'latin1').decode(bytes.subarray(value.start, value.end)))
    }
  return parts.get(NAMES.common) ?? parts.get(NAMES.organisation) ?? null
}

export function signerOf(bytes: Uint8Array): { name: string | null; issuer: string | null } {
  const inside = (item: Item | undefined) => (item ? itemsOf(bytes, item.start, item.end) : [])
  const same = (one: Item | undefined, other: Item | undefined) => one && other && hexOf(bytes.subarray(one.from, one.end)) === hexOf(bytes.subarray(other.from, other.end))
  const [outer] = itemsOf(bytes, 0, bytes.length)
  const parts = inside(inside(inside(outer)[1])[0])
  const [signer] = inside(parts.findLast(({ tag }) => tag === 0x31))
  const [issuer, serial] = inside(inside(signer)[1])
  for (const held of inside(parts.find(({ tag }) => tag === 0xa0))) {
    const fields = inside(inside(held)[0]).filter(({ tag }) => tag !== 0xa0)
    if (same(fields[0], serial) && same(fields[2], issuer)) return { name: named(bytes, fields[4]), issuer: named(bytes, fields[2]) }
  }
  return { name: null, issuer: null }
}

function kindOf(bytes: Uint8Array, [from, first, second, last]: readonly [number, number, number, number], at: number): Signed['kind'] {
  const holds = bytes[first] === 0x3c && bytes[second - 1] === 0x3e && at < second + last
  if (from !== 0 || second <= first || second + last > bytes.length || !holds) return 'odd'
  if (!/^[0-9a-f\s]*$/i.test(latin(bytes.subarray(first + 1, second - 1)))) return 'odd'
  return latin(bytes.subarray(second + last)).trim() === '' ? 'whole' : 'later'
}

export function signaturesOf(bytes: Uint8Array, guarded: boolean): Signed[] {
  const text = latin(bytes)
  return [...text.matchAll(RANGE)].slice(0, MOST).map((found) => {
    const [, from = 0, first = 0, second = 0, last = 0] = found.map(Number)
    const kind = kindOf(bytes, [from, first, second, last], found.index)
    const start = text.lastIndexOf('obj', kind === 'odd' ? found.index : Math.min(first, found.index))
    const near = kind === 'odd' ? text.slice(start, found.index + NEAR) : `${text.slice(start, first)} ${text.slice(second, Math.max(second, found.index) + NEAR)}`
    const held = entries(near)
    const signer = kind === 'odd' ? { name: null, issuer: null } : signerOf(unhex(text.slice(first + 1, second - 1)))
    const told = (key: string) => (guarded ? null : wordsOf(held.get(key) ?? ''))
    return { name: signer.name ?? told('/Name'), issuer: signer.issuer, at: told('/M'), reason: told('/Reason'), place: told('/Location'), stamp: held.get('/SubFilter') === '/ETSI.RFC3161', kind }
  })
}
