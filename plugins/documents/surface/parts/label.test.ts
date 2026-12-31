import { expect, test } from 'vitest'
import { FORMATS, partsOf, pathOf, SHEET, spotOf } from './label.ts'
import { isSeparator } from './marks.ts'

test('every label lies on the sheet and its words beside the code', () => {
  for (const format of Object.values(FORMATS)) {
    const first = spotOf(format, 0)
    const last = spotOf(format, format.across * format.down - 1)
    expect(Math.min(first.x, first.y)).toBeGreaterThanOrEqual(0)
    expect(last.x + format.wide).toBeCloseTo(SHEET.wide - first.x)
    expect(last.y + format.high).toBeCloseTo(SHEET.high - first.y)
    for (const words of ['ASN00012', 'ABCDEFGHIJ999999999']) {
      const { left, letter } = partsOf(format, words)
      expect(left + words.length * letter * 0.68).toBeLessThanOrEqual(format.wide - 1 + 1e-9)
    }
  }
})

test('the drawn code says its words', () => {
  const { size, path } = pathOf('PATCHT')
  const scale = 6
  const side = (size + 8) * scale
  const light = new Uint8ClampedArray(side * side).fill(255)
  for (const [, x, y, wide] of path.matchAll(/M(\d+) (\d+)h(\d+)/g)) {
    for (let down = 0; down < scale; down += 1) {
      const from = ((Number(y) + 4) * scale + down) * side + (Number(x) + 4) * scale
      light.fill(0, from, from + Number(wide) * scale)
    }
  }

  expect([size, isSeparator({ light, width: side, height: side })]).toEqual([21, true])
})
