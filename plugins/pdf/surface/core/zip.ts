type Bytes = Uint8Array<ArrayBuffer>
export type Packed = { name: string; text: string }

const DAY = 0x5a21
const TABLE = Uint32Array.from({ length: 256 }, (_, at) => {
  let value = at
  for (let bit = 0; bit < 8; bit += 1) value = value & 1 ? 0xedb88320 ^ (value >>> 1) : value >>> 1
  return value >>> 0
})

function checked(bytes: Bytes): number {
  let sum = 0xffffffff
  for (const byte of bytes) sum = (TABLE[(sum ^ byte) & 0xff] ?? 0) ^ (sum >>> 8)
  return (sum ^ 0xffffffff) >>> 0
}

async function pressed(bytes: Bytes): Promise<Bytes> {
  return new Uint8Array(await new Response(new Blob([bytes]).stream().pipeThrough(new CompressionStream('deflate-raw'))).arrayBuffer())
}

function little(...parts: readonly (readonly [size: 2 | 4, value: number])[]): Bytes {
  const view = new DataView(new ArrayBuffer(parts.reduce((sum, [size]) => sum + size, 0)))
  let at = 0
  for (const [size, value] of parts) {
    if (size === 2) view.setUint16(at, value, true)
    else view.setUint32(at, value, true)
    at += size
  }
  return new Uint8Array(view.buffer)
}

export async function zipOf(files: readonly Packed[]): Promise<Bytes> {
  const words = new TextEncoder()
  const [parts, list]: [Bytes[], Bytes[]] = [[], []]
  let start = 0
  for (const { name, text } of files) {
    const [called, bytes] = [words.encode(name), words.encode(text)]
    const small = await pressed(bytes)
    const facts = [[2, 20], [2, 0x800], [2, 8], [2, 0], [2, DAY], [4, checked(bytes)], [4, small.length], [4, bytes.length], [2, called.length], [2, 0]] as const
    const head = little([4, 0x04034b50], ...facts)
    parts.push(head, called, small)
    list.push(little([4, 0x02014b50], [2, 20], ...facts, [2, 0], [2, 0], [2, 0], [4, 0], [4, start]), called)
    start += head.length + called.length + small.length
  }
  const size = list.reduce((sum, { length }) => sum + length, 0)
  const end = little([4, 0x06054b50], [2, 0], [2, 0], [2, files.length], [2, files.length], [4, size], [4, start], [2, 0])
  return new Uint8Array(await new Blob([...parts, ...list, end]).arrayBuffer())
}
