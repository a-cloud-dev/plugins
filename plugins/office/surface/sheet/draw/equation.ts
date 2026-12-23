import type { Equation, EquationItem } from '../types.ts'

type Pen = CanvasRenderingContext2D
type Glyph = Extract<EquationItem, { kind: 'glyph' }>

const PADDING = 4
const EM = 100
const MOST_STRETCH = 1.3
const THIN = 0.045
const FAMILIES = { serif: "'STIX Two Math', 'Cambria Math', 'Latin Modern Math', 'Times New Roman', serif", sans: 'Arial, sans-serif', mono: 'Consolas, monospace', large: "'STIX Two Math', 'Cambria Math', 'Times New Roman', serif" } as const

function drawLarge(pen: Pen, { text, box: [width, height, depth], at: [x, y] }: Glyph): void {
  pen.font = `${EM}px ${FAMILIES.large}`
  const seen = pen.measureText(text)
  const wide = seen.actualBoundingBoxLeft + seen.actualBoundingBoxRight
  const tall = seen.actualBoundingBoxAscent + seen.actualBoundingBoxDescent
  if (!wide || !tall) return
  pen.save()
  const down = (height + depth) / tall
  const across = Math.min(width / wide, down * MOST_STRETCH)
  pen.translate(x + (width - wide * across) / 2, y - height)
  pen.scale(across, down)
  pen.fillText(text, seen.actualBoundingBoxLeft, seen.actualBoundingBoxAscent)
  pen.restore()
}

function drawRoot(pen: Pen, { box: [width, height, depth], at: [x, y] }: Glyph): void {
  const top = y - height
  const tall = height + depth
  pen.strokeStyle = pen.fillStyle
  pen.lineJoin = 'round'
  pen.beginPath()
  pen.lineWidth = THIN
  pen.moveTo(x + width * 0.12, top + tall * 0.64)
  pen.lineTo(x + width * 0.3, top + tall * 0.55)
  pen.stroke()
  pen.beginPath()
  pen.lineWidth = THIN * 1.8
  pen.moveTo(x + width * 0.3, top + tall * 0.55)
  pen.lineTo(x + width * 0.55, top + tall * 0.96)
  pen.stroke()
  pen.beginPath()
  pen.lineWidth = THIN
  pen.moveTo(x + width * 0.55, top + tall * 0.96)
  pen.lineTo(x + width, top + THIN / 2)
  pen.stroke()
}

function drawGlyph(pen: Pen, glyph: Glyph): void {
  if (glyph.text === '√') return drawRoot(pen, glyph)
  if (glyph.family === 'large') return drawLarge(pen, glyph)
  const { text, size, at, box, bold, italic, family } = glyph
  pen.font = `${italic ? 'italic ' : ''}${bold ? '700 ' : ''}${EM}px ${FAMILIES[family]}`
  const scale = size / EM
  pen.save()
  pen.translate(at[0] + (box[0] - pen.measureText(text).width * scale) / 2, at[1])
  pen.scale(scale, scale)
  pen.fillText(text, 0, 0)
  pen.restore()
}

export function drawEquation(pen: Pen, { size: [wide, tall], items }: Equation, width: number, height: number, ink: string): void {
  const scale = Math.min((width - 2 * PADDING) / Math.max(wide, 0.01), (height - 2 * PADDING) / Math.max(tall, 0.01))
  if (!(scale > 0)) return
  pen.save()
  pen.translate((width - wide * scale) / 2, (height - tall * scale) / 2)
  pen.scale(scale, scale)
  pen.textAlign = 'left'
  pen.textBaseline = 'alphabetic'
  for (const item of items) {
    pen.fillStyle = item.colour ? `rgb(${item.colour.join(' ')})` : ink
    if (item.kind === 'glyph') drawGlyph(pen, item)
    else if (item.kind === 'rule') pen.fillRect(...item.at, item.size[0], Math.max(item.size[1], 0.6 / scale))
    else {
      pen.save()
      pen.translate(...item.at)
      const path = new Path2D(item.outline)
      if (item.filled) pen.fill(path)
      else {
        pen.strokeStyle = pen.fillStyle
        pen.lineWidth = 0.04
        pen.stroke(path)
      }
      pen.restore()
    }
  }
  pen.restore()
}
