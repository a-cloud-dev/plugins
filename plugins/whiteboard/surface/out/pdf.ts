import { PDFDocument, StandardFonts, TextRenderingMode, setTextRenderingMode } from 'pdf-lib'
import { placed } from '../draw/shapes.ts'
import { centre, turned } from '../model/geometry.ts'
import type { Measure } from '../model/layout.ts'
import type { Thing } from '../model/thing.ts'
import type { Piece } from './pieces.ts'

export type Sheet = { readonly piece: Piece; readonly jpeg: ArrayBuffer; readonly things: readonly Thing[] }

const POINTS = 0.75
const LARGEST = 14_000
const OUTSIDE = /[^\u0020-\u007e\u00a0-\u00ff]/g

export async function pdfOf(sheets: readonly Sheet[], title: string, measure: Measure): Promise<Uint8Array<ArrayBuffer>> {
  const made = await PDFDocument.create()
  made.setTitle(title)
  const font = await made.embedFont(StandardFonts.Helvetica)
  for (const { piece, jpeg, things } of sheets) {
    const { x, y, w, h } = piece.rect
    const step = Math.min(POINTS, LARGEST / Math.max(w, h))
    const page = made.addPage([w * step, h * step])
    page.drawImage(await made.embedJpg(jpeg), { x: 0, y: 0, width: w * step, height: h * step })
    page.setFont(font)
    page.pushOperators(setTextRenderingMode(TextRenderingMode.Invisible))
    for (const thing of things) {
      if (thing.text === '' || thing.kind === 'frame') continue
      const { lines, size, left, top, height } = placed(thing, measure)
      lines.forEach((line, at) => {
        const words = line.replace(OUTSIDE, ' ').trim()
        const spot = turned({ x: left, y: top + (at + 0.5) * height + size * 0.36 }, centre(thing), thing.angle)
        if (words !== '') page.drawText(words, { x: (spot.x - x) * step, y: (y + h - spot.y) * step, size: size * step })
      })
    }
  }
  return new Uint8Array(await made.save())
}
