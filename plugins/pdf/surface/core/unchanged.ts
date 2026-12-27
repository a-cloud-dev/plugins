import { hexOf, itemsOf, messageOf, type Item, type Message } from './der.ts'
import { unhex, type Signed } from './signatures.ts'

export type Check = 'same' | 'changed' | 'open'

type Bytes = Uint8Array<ArrayBuffer>
type Scheme = { key: RsaHashedImportParams | EcKeyImportParams; way: AlgorithmIdentifier | RsaPssParams | EcdsaParams; size: number }

const FORMATS = ['/adbe.pkcs7.detached', '/ETSI.CAdES.detached']
const HASHES: Record<string, string> = { '608648016503040201': 'SHA-256', '608648016503040202': 'SHA-384', '608648016503040203': 'SHA-512' }
const RSA: Record<string, string | null> = { '2a864886f70d010101': null, '2a864886f70d01010b': 'SHA-256', '2a864886f70d01010c': 'SHA-384', '2a864886f70d01010d': 'SHA-512' }
const PSS = '2a864886f70d01010a'
const ELLIPTIC: Record<string, string | null> = { '2a8648ce3d0201': null, '2a8648ce3d040302': 'SHA-256', '2a8648ce3d040303': 'SHA-384', '2a8648ce3d040304': 'SHA-512' }
const CURVES: Record<string, { name: string; size: number }> = { '2a8648ce3d030107': { name: 'P-256', size: 32 }, '2b81040022': { name: 'P-384', size: 48 }, '2b81040023': { name: 'P-521', size: 66 } }
const DIGEST = '2a864886f70d010904'

class Reader {
  constructor(readonly bytes: Bytes) {}
  inside = (item: Item | undefined): Item[] => (item ? itemsOf(this.bytes, item.start, item.end) : [])
  value = (item: Item | undefined): Bytes => this.bytes.slice(item?.start ?? 0, item?.end ?? 0)
  whole = (item: Item | undefined): Bytes => this.bytes.slice(item?.from ?? 0, item?.end ?? 0)
  name = (item: Item | undefined): string => (item?.tag === 0x06 ? hexOf(this.value(item)) : '')
}

function pssOf(read: Reader, settings: Item | undefined): Scheme | null {
  const parts = new Map(read.inside(settings).map((part) => [part.tag, read.inside(part)[0]]))
  const hash = HASHES[read.name(read.inside(parts.get(0xa0))[0])]
  const inner = HASHES[read.name(read.inside(read.inside(parts.get(0xa1))[1])[0])]
  const saltLength = parts.has(0xa2) ? read.value(parts.get(0xa2)).reduce((sum, byte) => sum * 256 + byte, 0) : 20
  return hash && hash === inner ? { key: { name: 'RSA-PSS', hash }, way: { name: 'RSA-PSS', saltLength }, size: 0 } : null
}

function schemeOf(read: Reader, { scheme, method }: Message, open: Item | undefined): Scheme | null {
  const [kind, settings] = read.inside(scheme)
  const id = read.name(kind)
  const digest = HASHES[read.name(read.inside(method)[0])]
  if (!digest) return null
  if (id === PSS) return pssOf(read, settings)
  const hash = RSA[id] ?? ELLIPTIC[id] ?? digest
  if (id in RSA) return { key: { name: 'RSASSA-PKCS1-v1_5', hash }, way: 'RSASSA-PKCS1-v1_5', size: 0 }
  const curve = CURVES[read.name(read.inside(read.inside(open)[0])[1])]
  return id in ELLIPTIC && curve ? { key: { name: 'ECDSA', namedCurve: curve.name }, way: { name: 'ECDSA', hash }, size: curve.size } : null
}

function flat(value: Bytes, size: number): Bytes | null {
  const read = new Reader(value)
  const numbers = read.inside(itemsOf(value, 0, value.length)[0]).map((part) => read.value(part))
  const joined = new Uint8Array(size * 2)
  if (numbers.length !== 2) return null
  for (const [at, number] of numbers.entries()) {
    const short = number.subarray(Math.max(0, number.findIndex((byte) => byte !== 0)))
    if (short.length > size) return null
    joined.set(short, size * (at + 1) - short.length)
  }
  return joined
}

function toldOf(read: Reader, told: Item): string | null {
  const values = read.inside(told).map(read.inside).filter(([kind]) => read.name(kind) === DIGEST).flatMap(([, set]) => read.inside(set))
  return values.length === 1 ? hexOf(read.value(values[0])) : null
}

async function look(bytes: Bytes, [from, first, second, last]: Signed['range']): Promise<Check> {
  const read = new Reader(unhex(new TextDecoder('latin1').decode(bytes.subarray(first + 1, second - 1))))
  const message = messageOf(read.bytes)
  const open = message?.certificate[5]
  const scheme = message && schemeOf(read, message, open)
  const hash = HASHES[read.name(read.inside(message?.method)[0])]
  if (!message?.value || !scheme || !hash) return 'open'
  const content = new Uint8Array(first - from + last)
  content.set(bytes.subarray(from, first))
  content.set(bytes.subarray(second, second + last), first - from)
  let said = content
  if (message.told) {
    const digest = toldOf(read, message.told)
    if (digest === null) return 'open'
    if (digest !== hexOf(new Uint8Array(await crypto.subtle.digest(hash, content)))) return 'changed'
    said = read.whole(message.told)
    said[0] = 0x31
  }
  const key = await crypto.subtle.importKey('spki', read.whole(open), scheme.key, false, ['verify'])
  const value = scheme.size ? flat(read.value(message.value), scheme.size) : read.value(message.value)
  return value && (await crypto.subtle.verify(scheme.way, key, value, said)) ? 'same' : 'changed'
}

export async function checkOf(bytes: Bytes, signed: Signed): Promise<Check> {
  if (signed.kind === 'odd' || !FORMATS.includes(signed.format)) return 'open'
  return look(bytes, signed.range).catch(() => 'open' as const)
}
