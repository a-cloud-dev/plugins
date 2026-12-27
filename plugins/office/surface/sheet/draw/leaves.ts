import type { Frame, Leaf, Paper, Window } from '../types.ts'
import type { Sight } from './cells.ts'
import { edgeText } from './edges.ts'
import type { Theme } from './colours.ts'

type Pen = CanvasRenderingContext2D
type Pages = { sight: Sight; theme: Theme; hint: (header: boolean) => string }

const HINT = 9

const holds = ([x, y, width, height]: Frame, left: number, top: number): boolean => left >= x && left <= x + width && top >= y && top <= y + height

export function leafAt({ paper }: Pick<Window, 'paper'>, x: number, y: number): 'body' | 'rim' | 'margin' | 'desk' {
  const leaf = paper?.leaves.find(({ frame }) => holds(frame, x, y))
  if (!paper || (leaf && holds(leaf.body, x, y))) return 'body'
  if (!leaf) return 'desk'
  const [, , top, bottom] = paper.margins
  return y < leaf.frame[1] + top * paper.dot || y > leaf.frame[1] + leaf.frame[3] - bottom * paper.dot ? 'rim' : 'margin'
}

function placed({ offset, zoom }: Sight, [x, y, width, height]: Frame): Frame {
  const [left, top] = [Math.round(offset[0] + x * zoom), Math.round(offset[1] + y * zoom)]
  return [left, top, Math.round(offset[0] + (x + width) * zoom) - left, Math.round(offset[1] + (y + height) * zoom) - top]
}

function around(pen: Pen, outside: readonly Frame[], inside: readonly Frame[], colour: string): void {
  pen.beginPath()
  for (const frame of [...outside, ...inside]) pen.rect(...frame)
  pen.fillStyle = colour
  pen.fill('evenodd')
}

function edges(pen: Pen, leaf: Leaf, { margins, width, dot }: Paper, { sight, theme, hint }: Pages): void {
  const [x, y] = placed(sight, leaf.frame)
  const scale = sight.zoom * dot
  const height = leaf.frame[3] / dot
  pen.save()
  pen.translate(x, y)
  pen.scale(scale, scale)
  const lines = [
    { texts: leaf.header, at: margins[4] + HINT, header: true },
    { texts: leaf.footer, at: height - margins[5], header: false },
  ]
  for (const { texts, at, header } of lines) {
    if (texts.some(({ text }) => text)) edgeText(pen, texts, { width, margins }, at, theme.ink)
    else edgeText(pen, [{ text: '', bold: false, italic: false, size: HINT }, { text: hint(header), bold: false, italic: false, size: HINT }], { width, margins }, at, theme.headInk)
  }
  pen.restore()
}

export function drawLeaves(pen: Pen, paper: Paper, pages: Pages): void {
  const { sight, theme } = pages
  const frames = paper.leaves.map(({ frame }) => placed(sight, frame))
  const bodies = paper.leaves.map(({ body }) => placed(sight, body)).map(([x, y, width, height]): Frame => [x - 1, y - 1, width + 1, height + 1])
  pen.save()
  around(pen, [sight.clip], frames, theme.desk)
  around(pen, frames, bodies, theme.paper)
  pen.strokeStyle = theme.line
  pen.lineWidth = 1
  paper.leaves.forEach((leaf, at) => {
    const [x, y, width, height] = frames[at] ?? leaf.frame
    pen.strokeRect(x - 0.5, y - 0.5, width + 1, height + 1)
    if (leaf.number) return edges(pen, leaf, paper, pages)
    pen.globalAlpha = 0.55
    pen.fillStyle = theme.desk
    pen.fillRect(x, y, width, height)
    pen.globalAlpha = 1
  })
  pen.restore()
}
