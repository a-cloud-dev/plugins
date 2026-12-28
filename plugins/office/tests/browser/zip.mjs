import { inflateRawSync } from 'node:zlib'

const HEAD = 0x02014b50

function* parts(bytes) {
  const zip = Buffer.from(bytes)
  for (let at = zip.indexOf('PK\x01\x02', 0, 'latin1'); at >= 0 && zip.readUInt32LE(at) === HEAD; ) {
    const [name, extra, note] = [28, 30, 32].map((field) => zip.readUInt16LE(at + field))
    const local = zip.readUInt32LE(at + 42)
    const start = local + 30 + zip.readUInt16LE(local + 26) + zip.readUInt16LE(local + 28)
    const packed = zip.subarray(start, start + zip.readUInt32LE(at + 20))
    yield { name: zip.toString('utf8', at + 46, at + 46 + name), read: () => (zip.readUInt16LE(at + 10) ? inflateRawSync(packed) : packed) }
    at += 46 + name + extra + note
  }
}

export const part = (bytes, wanted) => parts(bytes).find(({ name }) => name === wanted)?.read().toString('utf8') ?? ''

export const holds = (bytes, wanted) => parts(bytes).some(({ read }) => read().includes(wanted) || read().includes(wanted.toString('base64')))
