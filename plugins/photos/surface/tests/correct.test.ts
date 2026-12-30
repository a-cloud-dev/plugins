import { expect, test } from 'vitest'
import { describedLike, turnedFile, turnedOn, turnIn } from '../correct/described.ts'
import { ALL, cutOf, isAll, moved, pulled, shaped, turnedRight } from '../correct/frame.ts'
import { isMoving } from '../correct/writing.ts'

const EXIF = [0x45, 0x78, 0x69, 0x66, 0, 0]
const REST = [0xff, 0xda, 0, 2, 9, 8, 7, 0xff, 0xd9]
const short = (value: number) => [value & 255, value >> 8]
const long = (value: number) => [...short(value & 0xffff), ...short(value >>> 16)]
const entry = (tag: number, kind: number, count: number, value: number) => [...short(tag), ...short(kind), ...long(count), ...long(value)]
const table = (entries: number[][], next = 0) => [...short(entries.length), ...entries.flat(), ...long(next)]
const jpeg = (tiff: number[]) => new Uint8Array([0xff, 0xd8, 0xff, 0xe1, (tiff.length + 8) >> 8, (tiff.length + 8) & 255, ...EXIF, ...tiff, ...REST])
const bytesOf = async (blob: Blob) => new Uint8Array(await blob.arrayBuffer())
const holds = (bytes: Uint8Array, signs: number[]) => bytes.some((_, at) => signs.every((sign, index) => bytes[at + index] === sign))

const HEAD = [0x49, 0x49, 42, 0, 8, 0, 0, 0]
const make = entry(0x010f, 2, 4, 0x00414243)
const full = () => {
  const [first, details] = [8, 8 + 2 + 36 + 4]
  const second = details + 2 + 36 + 4
  const maker = second + 2 + 24 + 4
  return [
    ...HEAD,
    ...table([make, entry(0x0112, 3, 1, 6), entry(0x8769, 4, 1, details)], second),
    ...table([entry(0x927c, 7, 6, maker), entry(0xa002, 4, 1, 4000), entry(0xa003, 3, 1, 3000)]),
    ...table([entry(0x0201, 4, 1, maker + 6), entry(0x0202, 4, 1, 5)]),
    ...[61, 62, 63, 64, 65, 66],
    ...[0xff, 0xd8, 77, 78, 79],
    first,
  ]
}

test('turning goes round in four steps, for mirrored pictures too', () => {
  expect([1, 6, 3, 8].map((turn) => turnedOn(turn, 1))).toEqual([6, 3, 8, 1])
  expect([2, 7, 4, 5].map((turn) => turnedOn(turn, 1))).toEqual([7, 4, 5, 2])
  expect([1, 2, 3, 4, 5, 6, 7, 8].map((turn) => turnedOn(turnedOn(turn, 3), 1))).toEqual([1, 2, 3, 4, 5, 6, 7, 8])
})

test('turning a jpeg changes one number and leaves the picture as it is', async () => {
  const file = jpeg(full())
  const turned = await bytesOf(turnedFile(file, 3))

  expect(turnIn(file)).toBe(6)
  expect(turnIn(turned)).toBe(3)
  expect(turned.length).toBe(file.length)
  expect([...turned].filter((byte, at) => byte !== file[at])).toEqual([3])
})

test('a description without a turn gets one, and one is made where there is none', async () => {
  const lacking = await bytesOf(turnedFile(jpeg([...HEAD, ...table([make, entry(0x0131, 2, 4, 0x00444546)])]), 8))
  const bare = await bytesOf(turnedFile(new Uint8Array([0xff, 0xd8, ...REST]), 6))

  expect(turnIn(lacking)).toBe(8)
  expect(holds(lacking, make)).toBe(true)
  expect(holds(lacking, [0x46, 0x45, 0x44])).toBe(true)
  expect(turnIn(bare)).toBe(6)
  expect([...lacking.slice(-REST.length)]).toEqual(REST)
  expect([...bare.slice(-REST.length)]).toEqual(REST)
})

test('a cropped picture keeps its camera and loses the old small picture inside', async () => {
  const cropped = await bytesOf(describedLike(jpeg(full()), new Uint8Array([0xff, 0xd8, ...REST]), { width: 1200, height: 900 }))

  expect(turnIn(cropped)).toBe(1)
  expect(holds(cropped, make)).toBe(true)
  expect(holds(cropped, [77, 78, 79])).toBe(false)
  expect(holds(cropped, [61, 62, 63])).toBe(false)
  expect(holds(cropped, entry(0xa002, 4, 1, 1200))).toBe(true)
  expect(holds(cropped, entry(0xa003, 4, 1, 900))).toBe(true)
})

test('a broken description stands upright', () => {
  expect(turnIn(jpeg([0x49, 0x49, 42, 0, 255, 255, 255, 255]))).toBe(1)
  expect(turnIn(new Uint8Array([0xff, 0xd8, 0xff, 0xe1, 255, 255, 1]))).toBe(1)
  expect(turnIn(new Uint8Array())).toBe(1)
})

test('the frame stays inside the picture and never vanishes', () => {
  const frame = { left: 0.25, top: 0.25, width: 0.5, height: 0.5 }

  expect(moved(frame, 5, -5)).toEqual({ ...frame, left: 0.5, top: 0 })
  expect(pulled(frame, ['top', 'left'], -5, -5)).toEqual({ left: 0, top: 0, width: 0.75, height: 0.75 })
  expect(pulled(frame, ['right'], -5, 1)).toEqual({ ...frame, width: 0.05 })
  expect(isAll(ALL)).toBe(true)
  expect(isAll(frame)).toBe(false)
})

test('a fixed shape stays while the frame is pulled', () => {
  const frame = shaped(ALL, 0.5)
  expect(frame).toEqual({ left: 0.25, top: 0, width: 0.5, height: 1 })
  for (const [across, down] of [[-0.2, -0.1], [3, 3], [-3, -3]] as const) {
    const { left, top, width, height } = pulled(frame, ['bottom', 'right'], across, down, 0.5)
    expect(width / height).toBeCloseTo(0.5)
    expect(Math.max(left + width, top + height)).toBeLessThanOrEqual(1.000001)
  }
  expect(shaped(ALL, 2)).toEqual({ left: 0, top: 0.25, width: 1, height: 0.5 })
})

test('the frame turns with the picture', () => {
  const frame = { left: 0, top: 0, width: 0.5, height: 0.25 }
  expect(turnedRight(frame)).toEqual({ left: 0.75, top: 0, width: 0.25, height: 0.5 })
  expect(turnedRight(turnedRight(turnedRight(turnedRight(frame))))).toEqual(frame)
})

test('a cut has whole points and at least one', () => {
  expect(cutOf({ left: 0.1, top: 0.2, width: 0.9, height: 0.00001 }, 333, 100)).toEqual({ x: 33, y: 20, width: 300, height: 1 })
})

test('a picture that moves is known by its head', () => {
  const moving = new TextEncoder().encode('RIFF....WEBPVP8X..........ANIM')
  expect(isMoving('image/webp', moving)).toBe(true)
  expect(isMoving('image/webp', moving.slice(0, 20))).toBe(false)
  expect(isMoving('image/jpeg', moving)).toBe(false)
})
