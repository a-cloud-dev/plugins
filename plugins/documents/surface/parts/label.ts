import ErrorCorrectionLevel from '@zxing/library/esm/core/qrcode/decoder/ErrorCorrectionLevel'
import Encoder from '@zxing/library/esm/core/qrcode/encoder/Encoder'

export type Format = { across: number; down: number; wide: number; high: number; gap: number }
export type Spot = { x: number; y: number }

export const SHEET = { wide: 210, high: 297 }

export const FORMATS: Readonly<Record<string, Format>> = {
  small: { across: 7, down: 27, wide: 25.4, high: 10, gap: 2.5 },
  middle: { across: 5, down: 13, wide: 38.1, high: 21.2, gap: 2.5 },
  large: { across: 3, down: 8, wide: 70, high: 37, gap: 0 },
}

const MARGIN = 1
const BESIDE = 1.6
const LETTER = 0.68
const HIGHEST = 5

export const spotOf = ({ across, down, wide, high, gap }: Format, at: number): Spot => ({
  x: (SHEET.wide - across * wide - (across - 1) * gap) / 2 + (at % across) * (wide + gap),
  y: (SHEET.high - down * high) / 2 + Math.floor(at / across) * high,
})

export function pathOf(words: string): { size: number; path: string } {
  const code = Encoder.encode(words, ErrorCorrectionLevel.M).getMatrix()
  const size = code.getWidth()
  let path = ''
  for (let y = 0; y < size; y += 1) {
    for (let x = 0; x < size; x += 1) {
      if (code.get(x, y) !== 1) continue
      const from = x
      while (x + 1 < size && code.get(x + 1, y) === 1) x += 1
      path += `M${from} ${y}h${x + 1 - from}v1h${from - x - 1}z`
    }
  }
  return { size, path }
}

export function partsOf({ wide, high }: Format, words: string) {
  const side = high - 2 * MARGIN
  const left = MARGIN + side + BESIDE
  return { side, margin: MARGIN, left, letter: Math.min(HIGHEST, side / 3, (wide - left - MARGIN) / (words.length * LETTER)) }
}
