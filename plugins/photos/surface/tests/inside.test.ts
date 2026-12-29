import { expect, test } from 'vitest'
import { jpegsIn } from '../timeline/inside.ts'

const EXIF = [0x45, 0x78, 0x69, 0x66, 0, 0]
const turned = [...EXIF, 0x49, 0x49, 42, 0, 8, 0, 0, 0, 1, 0, 0x12, 1, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0]
const file = (...bytes: number[]) => new Uint8Array(bytes).buffer
const bytesOf = async (blob: Blob | undefined) => [...new Uint8Array((await blob?.arrayBuffer()) ?? new ArrayBuffer(0))]

test('a file without a jpeg inside has nothing to show', () => {
  expect(jpegsIn(file(0, 1, 2, 0xff, 0xd8, 3))).toEqual([])
  expect(jpegsIn(file())).toEqual([])
})

test('a jpeg inside keeps its content and the turn of the photo', async () => {
  const [found] = jpegsIn(file(7, ...turned, 0xff, 0xd8, 0xff, 0xdb, 9))
  const bytes = await bytesOf(found)

  expect(bytes.slice(0, 4)).toEqual([0xff, 0xd8, 0xff, 0xe1])
  expect(bytes[31]).toBe(6)
  expect(bytes.slice(-3)).toEqual([0xff, 0xdb, 9])
  expect(bytes.length).toBe(2 + 2 + 34 + 3)
})

test('a broken description or many false starts do no harm', () => {
  const starts = Array.from({ length: 50 }, () => [0xff, 0xd8, 0xff]).flat()

  expect(jpegsIn(file(...EXIF, 0x49, 0x49, 42, 0, 255, 255, 255, 255, 0, 0, 0, 0)).length).toBe(0)
  expect(jpegsIn(file(...starts)).length).toBe(6)
})
