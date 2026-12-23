import { inflateRawSync } from 'node:zlib'

const HEAD = 0x02014b50

export function part(bytes, wanted) {
  const zip = Buffer.from(bytes)
  for (let at = zip.indexOf('PK\x01\x02', 0, 'latin1'); at >= 0 && zip.readUInt32LE(at) === HEAD; ) {
    const [name, extra, note] = [28, 30, 32].map((field) => zip.readUInt16LE(at + field))
    if (zip.toString('utf8', at + 46, at + 46 + name) === wanted) {
      const local = zip.readUInt32LE(at + 42)
      const start = local + 30 + zip.readUInt16LE(local + 26) + zip.readUInt16LE(local + 28)
      const packed = zip.subarray(start, start + zip.readUInt32LE(at + 20))
      return (zip.readUInt16LE(at + 10) ? inflateRawSync(packed) : packed).toString('utf8')
    }
    at += 46 + name + extra + note
  }
  return ''
}
