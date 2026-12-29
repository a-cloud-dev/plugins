const HEAD = 1024 * 1024
const MOST = 6
const TURN_TAG = 0x0112
const EXIF = [0x45, 0x78, 0x69, 0x66, 0, 0]

const isAt = (bytes: Uint8Array, at: number, signs: readonly number[]) => signs.every((sign, index) => bytes[at + index] === sign)

function startsOf(bytes: Uint8Array): number[] {
  const found: number[] = []
  for (let at = bytes.indexOf(0xff); at >= 0 && found.length < MOST; at = bytes.indexOf(0xff, at + 1)) {
    if (isAt(bytes, at, [0xff, 0xd8, 0xff])) found.push(at)
  }
  return found
}

function turnOf(bytes: Uint8Array): number {
  for (let at = bytes.indexOf(EXIF[0] ?? 0); at >= 0 && at + 16 < bytes.length; at = bytes.indexOf(EXIF[0] ?? 0, at + 1)) {
    if (!isAt(bytes, at, EXIF)) continue
    const start = at + EXIF.length
    const view = new DataView(bytes.buffer, bytes.byteOffset + start, bytes.length - start)
    const isLittle = view.getUint16(0) === 0x4949
    const table = view.getUint32(4, isLittle)
    if (table + 2 > view.byteLength) continue
    const count = view.getUint16(table, isLittle)
    for (let entry = table + 2; entry < table + 2 + count * 12 && entry + 12 <= view.byteLength; entry += 12) {
      if (view.getUint16(entry, isLittle) === TURN_TAG) return view.getUint16(entry + 8, isLittle)
    }
  }
  return 1
}

const turning = (turn: number) => new Uint8Array([0xff, 0xd8, 0xff, 0xe1, 0, 34, ...EXIF, 0x4d, 0x4d, 0, 42, 0, 0, 0, 8, 0, 1, 1, 0x12, 0, 3, 0, 0, 0, 1, 0, turn, 0, 0, 0, 0, 0, 0])

export function jpegsIn(whole: ArrayBuffer): Blob[] {
  const bytes = new Uint8Array(whole, 0, Math.min(whole.byteLength, HEAD))
  const turn = turnOf(bytes)
  return startsOf(bytes).map((at) => new Blob([turning(turn >= 1 && turn <= 8 ? turn : 1), new Uint8Array(whole, at + 2)], { type: 'image/jpeg' }))
}

export async function smallIn(whole: ArrayBuffer): Promise<Blob | undefined> {
  let best: { blob: Blob; width: number } | undefined
  for (const blob of jpegsIn(whole)) {
    try {
      const picture = await createImageBitmap(blob)
      if (!best || picture.width > best.width) best = { blob, width: picture.width }
      picture.close()
    } catch {
      continue
    }
  }
  return best?.blob
}
