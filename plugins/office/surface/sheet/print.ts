import { drawCells } from './draw/cells.ts'
import { LIGHT } from './draw/colours.ts'
import type { Drawings } from './draw/objects.ts'
import { drawThings } from './draw/painter.ts'
import { letters } from './names.ts'
import type { SheetSession } from './session.ts'
import type { Frame, Line, Part } from './types.ts'

type Text = { text: string; bold: boolean; italic: boolean; size: number }
type Span = readonly [from: number, to: number, first: number, last: number]
type Page = {
  sheet: number
  width: number
  height: number
  margins: readonly [left: number, right: number, top: number, bottom: number, header: number, footer: number]
  scale: number
  rows: Span
  cols: Span
  header: readonly Text[]
  footer: readonly Text[]
  gridlines: boolean
  headings: boolean
  centre: readonly [boolean, boolean]
}

const DOTS = 200 / 72
const POINTS = 0.75
const HEAD = [36, 20] as const

type Pen = CanvasRenderingContext2D

const lengthOf = (lines: readonly Line[]): number => lines.reduce((sum, [, , size]) => sum + size, 0)

function edgeText(pen: Pen, texts: readonly Text[], { width, margins }: Page, y: number): void {
  texts.forEach(({ text, bold, italic, size }, at) => {
    if (!text) return
    pen.font = `${italic ? 'italic ' : ''}${bold ? '700 ' : ''}${size}px "Office Narrow", Carlito, sans-serif`
    pen.fillStyle = '#111111'
    pen.textAlign = (['left', 'center', 'right'] as const)[at] ?? 'left'
    const x = [margins[0], width / 2, width - margins[1]][at] ?? margins[0]
    text.split('\n').forEach((line, row) => pen.fillText(line, x, y + row * size * 1.2))
  })
}

function headings(pen: Pen, part: Part, at: Frame, scale: number): void {
  const [left, top] = at
  const [wide, high] = [HEAD[0] * scale, HEAD[1] * scale]
  pen.save()
  pen.strokeStyle = '#888888'
  pen.lineWidth = 0.4
  pen.fillStyle = '#333333'
  pen.textAlign = 'center'
  pen.textBaseline = 'middle'
  pen.font = `${8.5 * scale * 1.3}px "Office Narrow", Carlito, sans-serif`
  let x = left
  for (const [index, , size] of part.cols) {
    pen.strokeRect(x, top - high, size * scale, high)
    pen.fillText(letters(index), x + (size * scale) / 2, top - high / 2)
    x += size * scale
  }
  let y = top
  for (const [index, , size] of part.rows) {
    pen.strokeRect(left - wide, y, wide, size * scale)
    pen.fillText(String(index + 1), left - wide / 2, y + (size * scale) / 2)
    y += size * scale
  }
  pen.restore()
}

type Block = { first: Line; last: Line; at: number; size: number }

function blocksOf(lines: readonly Line[], [from, to]: Span): Block[] {
  const titles = lines.filter(([index]) => to > from && index >= from && index < to)
  const rest = lines.filter((line) => !titles.includes(line))
  let at = 0
  return [titles, rest].flatMap((group) => {
    const [first, last] = [group[0], group.at(-1)]
    if (!first || !last) return []
    const block = { first, last, at, size: lengthOf(group) }
    at += block.size
    return [block]
  })
}

async function drawPage(session: SheetSession, drawings: Drawings, page: Page): Promise<HTMLCanvasElement> {
  const canvas = document.createElement('canvas')
  canvas.width = Math.round(page.width * DOTS)
  canvas.height = Math.round(page.height * DOTS)
  canvas.style.width = `${page.width}pt`
  canvas.style.height = `${page.height}pt`
  const pen = canvas.getContext('2d')
  const part = await session.engine.call<Part | null>('part', page.sheet, new Uint32Array(page.rows), new Uint32Array(page.cols))
  if (!pen || !part) return canvas
  const { revision, sheet } = session.store.get().view
  if (part.objects.length && page.sheet === sheet) await drawings.all(part.objects, page.sheet, revision)
  pen.scale(DOTS, DOTS)
  pen.fillStyle = '#ffffff'
  pen.fillRect(0, 0, page.width, page.height)
  const scale = page.scale * POINTS
  const [left, right, top, bottom, head, foot] = page.margins
  const own = page.headings ? HEAD : ([0, 0] as const)
  const [wide, high] = [(lengthOf(part.cols) + own[0]) * scale, (lengthOf(part.rows) + own[1]) * scale]
  const x = left + own[0] * scale + (page.centre[0] ? Math.max(0, (page.width - left - right - wide) / 2) : 0)
  const y = top + own[1] * scale + (page.centre[1] ? Math.max(0, (page.height - top - bottom - high) / 2) : 0)
  edgeText(pen, page.header, page, head + 9)
  edgeText(pen, page.footer, page, page.height - foot)
  if (page.headings) headings(pen, part, [x, y, wide, high], scale)
  for (const across of blocksOf(part.cols, page.cols)) {
    for (const down of blocksOf(part.rows, page.rows)) {
      const clip: Frame = [(x + across.at * scale) * DOTS, (y + down.at * scale) * DOTS, across.size * scale * DOTS, down.size * scale * DOTS]
      const offset = [clip[0] - across.first[1] * scale * DOTS, clip[1] - down.first[1] * scale * DOTS] as const
      const sight = { offset, clip, zoom: scale * DOTS, theme: LIGHT, printing: true, hidden: null }
      pen.save()
      pen.setTransform(1, 0, 0, 1, 0, 0)
      pen.beginPath()
      pen.rect(clip[0] - 1, clip[1] - 1, clip[2] + 2, clip[3] + 2)
      pen.clip()
      drawCells(pen, { ...part, gridlines: page.gridlines }, sight)
      drawThings(pen, part.objects, sight, page.sheet, { drawings, revision, moved: null })
      pen.restore()
    }
  }
  return canvas
}

export async function printed(session: SheetSession, drawings: Drawings, name: string): Promise<HTMLElement> {
  const holder = document.createElement('div')
  holder.className = 'printed'
  const pages = (await session.engine.call<Page[] | null>('pages', name, false)) ?? []
  const sizes = new Set<string>()
  for (const page of pages) {
    const canvas = await drawPage(session, drawings, page)
    canvas.style.page = `p${Math.round(page.width)}x${Math.round(page.height)}`
    sizes.add(`@page p${Math.round(page.width)}x${Math.round(page.height)} { size: ${page.width}pt ${page.height}pt; margin: 0; }`)
    holder.append(canvas)
  }
  const style = document.createElement('style')
  style.textContent = [...sizes].join('\n')
  holder.append(style)
  return holder
}
