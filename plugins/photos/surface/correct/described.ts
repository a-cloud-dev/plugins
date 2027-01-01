const EXIF = [0x45, 0x78, 0x69, 0x66, 0, 0]
const TURN = 0x0112
const DETAILS = 0x8769
const MAKER = 0x927c
const SMALL_AT = 0x0201
const SMALL_LENGTH = 0x0202
const WIDTH = 0xa002
const HEIGHT = 0xa003
const LONGEST = 65_533
const SHORT = 3
const LONG = 4

export type Size = { width: number; height: number }

type Part = { at: number; end: number }
type Entry = { tag: number; at: number }

const isAt = (bytes: Uint8Array, at: number, signs: readonly number[]) => signs.every((sign, index) => bytes[at + index] === sign)

function descriptionIn(bytes: Uint8Array): Part | undefined {
  for (let at = 2; at + 4 <= bytes.length && bytes[at] === 0xff && bytes[at + 1] !== 0xda; ) {
    const end = at + 2 + (bytes[at + 2] ?? 0) * 256 + (bytes[at + 3] ?? 0)
    if (end > bytes.length || end < at + 4) return undefined
    if (bytes[at + 1] === 0xe1 && isAt(bytes, at + 4, EXIF)) return { at, end }
    at = end
  }
  return undefined
}

class Tables {
  readonly bytes: Uint8Array
  private readonly view: DataView
  private readonly isLittle: boolean

  constructor(bytes: Uint8Array) {
    this.bytes = bytes
    this.view = new DataView(bytes.buffer, bytes.byteOffset, bytes.length)
    this.isLittle = this.view.getUint16(0) === 0x4949
  }
  short = (at: number) => this.view.getUint16(at, this.isLittle)
  long = (at: number) => this.view.getUint32(at, this.isLittle)
  putShort = (at: number, value: number) => this.view.setUint16(at, value, this.isLittle)
  putLong = (at: number, value: number) => this.view.setUint32(at, value, this.isLittle)
  first = () => this.long(4)
  entries = (table: number): Entry[] => Array.from({ length: this.short(table) }, (_, index) => table + 2 + index * 12).map((at) => ({ tag: this.short(at), at }))
  find = (table: number, tag: number) => this.entries(table).find((entry) => entry.tag === tag)?.at
  end = (table: number) => table + 2 + this.short(table) * 12
  put = (table: number, tag: number, value: number) => {
    const at = this.find(table, tag)
    if (at === undefined) return
    this.putShort(at + 2, LONG)
    this.putLong(at + 4, 1)
    this.putLong(at + 8, value)
  }
  clear = (from: number, length: number) => this.bytes.fill(0, from, from + length)
}

function withTurn(tables: Tables, turn: number): Tables {
  const table = tables.first()
  const known = tables.find(table, TURN)
  if (known !== undefined) {
    tables.putShort(known + 2, SHORT)
    tables.putLong(known + 4, 1)
    tables.clear(known + 8, 4)
    tables.putShort(known + 8, turn)
    return tables
  }
  const start = tables.bytes.length + (tables.bytes.length % 2)
  const kept = tables.entries(table)
  const before = kept.filter(({ tag }) => tag < TURN).length
  const next = tables.long(tables.end(table))
  const longer = new Uint8Array(start + 2 + (kept.length + 1) * 12 + 4)
  longer.set(tables.bytes)
  const made = new Tables(longer)
  made.putLong(4, start)
  made.putShort(start, kept.length + 1)
  kept.forEach(({ at }, index) => longer.set(tables.bytes.subarray(at, at + 12), start + 2 + (index < before ? index : index + 1) * 12))
  const own = start + 2 + before * 12
  made.putShort(own, TURN)
  made.putShort(own + 2, SHORT)
  made.putLong(own + 4, 1)
  made.putShort(own + 8, turn)
  made.putLong(made.end(start), next)
  return made
}

function withoutOld(tables: Tables, { width, height }: Size): void {
  const table = tables.first()
  const next = tables.long(tables.end(table))
  if (next > 0 && next + 2 < tables.bytes.length) {
    const [at, length] = [SMALL_AT, SMALL_LENGTH].map((tag) => tables.find(next, tag))
    if (at !== undefined && length !== undefined) tables.clear(tables.long(at + 8), tables.long(length + 8))
  }
  tables.putLong(tables.end(table), 0)
  const details = tables.find(table, DETAILS)
  if (details === undefined) return
  const inside = tables.long(details + 8)
  const maker = tables.find(inside, MAKER)
  if (maker !== undefined && tables.long(maker + 4) > 4) tables.clear(tables.long(maker + 8), tables.long(maker + 4))
  tables.put(inside, WIDTH, width)
  tables.put(inside, HEIGHT, height)
}

const plain = () => new Tables(new Uint8Array([0x4d, 0x4d, 0, 42, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0]))

const tablesIn = (bytes: Uint8Array, part: Part | undefined) => (part ? new Tables(bytes.slice(part.at + 4 + EXIF.length, part.end)) : plain())

function segment({ bytes }: Tables): Uint8Array<ArrayBuffer> {
  const length = bytes.length + EXIF.length + 2
  if (length > LONGEST) throw new Error('the description of the picture is too long')
  return new Uint8Array([0xff, 0xe1, length >> 8, length & 0xff, ...EXIF, ...bytes])
}

export function turnIn(bytes: Uint8Array): number {
  const part = descriptionIn(bytes)
  if (!part) return 1
  try {
    const tables = tablesIn(bytes, part)
    const at = tables.find(tables.first(), TURN)
    const turn = at === undefined ? 1 : tables.short(at + 8)
    return turn >= 1 && turn <= 8 ? turn : 1
  } catch {
    return 1
  }
}

export function turnedFile(bytes: Uint8Array<ArrayBuffer>, turn: number): Blob {
  const part = descriptionIn(bytes)
  const written = segment(withTurn(tablesIn(bytes, part), turn))
  const [before, after] = part ? [part.at, part.end] : [2, 2]
  return new Blob([bytes.subarray(0, before), written, bytes.subarray(after)], { type: 'image/jpeg' })
}

export function describedLike(from: Uint8Array, picture: Uint8Array<ArrayBuffer>, size: Size): Blob {
  const part = descriptionIn(from)
  if (!part) return new Blob([picture], { type: 'image/jpeg' })
  const tables = withTurn(tablesIn(from, part), 1)
  withoutOld(tables, size)
  return new Blob([picture.subarray(0, 2), segment(tables), picture.subarray(2)], { type: 'image/jpeg' })
}

const RINGS = [[1, 6, 3, 8], [2, 7, 4, 5]] as const

export function turnedOn(turn: number, quarters: number): number {
  const ring = RINGS.find((one) => one.some((known) => known === turn)) ?? RINGS[0]
  const at = ring.findIndex((known) => known === turn)
  return ring[(at + quarters) % 4] ?? 1
}
