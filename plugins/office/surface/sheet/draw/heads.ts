import { letters } from '../names.ts'
import type { Area, Group, Line, Window } from '../types.ts'
import type { Theme } from './colours.ts'
import { shownX, shownY, type Lens } from './lens.ts'

type Pen = CanvasRenderingContext2D

export const HEAD_HEIGHT = 22
export const STEP = 14

export const headsOf = (window: Window | null, digits: number, headings: boolean): readonly [width: number, height: number] => {
  const levels = (side: 'rows' | 'cols') => (window?.outline?.[side].levels ? (window.outline[side].levels + 1) * STEP + 4 : 0)
  return [(headings ? Math.max(34, digits * 8 + 14) : 0) + levels('rows'), (headings ? HEAD_HEIGHT : 0) + levels('cols')]
}

type Marked = 'none' | 'part' | 'whole'

function marked(areas: readonly Area[], line: number, rows: boolean): Marked {
  let found: Marked = 'none'
  for (const [top, left, bottom, right] of areas) {
    const [from, to] = rows ? [top, bottom] : [left, right]
    if (line < from || line > to) continue
    if (rows ? left === 0 && right === 16_383 : top === 0 && bottom === 1_048_575) return 'whole'
    found = 'part'
  }
  return found
}

function head(pen: Pen, theme: Theme, on: Marked, text: string, x: number, y: number, width: number, height: number, rows: boolean): void {
  pen.fillStyle = on === 'whole' ? theme.tint : on === 'part' ? theme.headOn : theme.head
  pen.fillRect(x, y, width, height)
  pen.fillStyle = theme.line
  if (rows) pen.fillRect(x, y + height - 1, width, 1)
  else pen.fillRect(x + width - 1, y, 1, height)
  if (on !== 'none') {
    pen.fillStyle = theme.tint
    if (rows) pen.fillRect(x + width - 2, y, 2, height)
    else pen.fillRect(x, y + height - 2, width, 2)
  }
  if (rows ? height < 9 : width < 12) return
  pen.fillStyle = on === 'whole' ? theme.paper : on === 'part' ? theme.ink : theme.headInk
  pen.fillText(text, x + width / 2, y + height / 2 + 0.5)
}

export type Knob = { x: number; y: number; group: Group; rows: boolean }

export function knobs(lens: Lens): Knob[] {
  const { window, heads } = lens
  const found: Knob[] = []
  for (const rows of [true, false]) {
    const side = window.outline?.[rows ? 'rows' : 'cols']
    const lines: readonly Line[] = rows ? window.rows : window.cols
    for (const group of side?.groups ?? []) {
      const line = lines.find(([index]) => index === group[3])
      if (!line) continue
      const middle = line[1] + line[2] / 2
      const across = 4 + (group[0] - 0.5) * STEP
      const at = rows ? shownY(lens, middle) : shownX(lens, middle)
      if (at > heads[rows ? 1 : 0]) found.push(rows ? { x: across, y: at, group, rows } : { x: at, y: across, group, rows })
    }
  }
  return found
}

function brackets(pen: Pen, lens: Lens, theme: Theme): void {
  const { window, heads } = lens
  pen.strokeStyle = theme.headInk
  pen.lineWidth = 1
  for (const { x, y, group, rows } of knobs(lens)) {
    const [, start, end, summary, folded] = group
    const lines = rows ? window.rows : window.cols
    const first = lines.find(([index]) => index >= start && index <= end)
    const last = lines.findLast(([index]) => index >= start && index <= end)
    pen.strokeRect(Math.round(x) - 4.5, Math.round(y) - 4.5, 9, 9)
    pen.beginPath()
    pen.moveTo(x - 2.5, y)
    pen.lineTo(x + 2.5, y)
    if (folded) {
      pen.moveTo(x, y - 2.5)
      pen.lineTo(x, y + 2.5)
    } else if (first && last) {
      const place = (at: number) => Math.max(rows ? heads[1] : heads[0], rows ? shownY(lens, at) : shownX(lens, at))
      const from = place(first[1]) + 3
      const to = place(last[1] + last[2])
      const near = summary > end ? to : from
      if (rows) {
        pen.moveTo(x, near)
        pen.lineTo(x, summary > end ? from : to)
      } else {
        pen.moveTo(near, y)
        pen.lineTo(summary > end ? from : to, y)
      }
    }
    pen.stroke()
  }
}

export function levelButtons({ window, heads }: Lens): { x: number; y: number; level: number; rows: boolean }[] {
  const found = []
  for (const rows of [true, false]) {
    const levels = window.outline?.[rows ? 'rows' : 'cols'].levels ?? 0
    for (let level = 1; levels && level <= levels + 1; level += 1) {
      const across = 4 + (level - 0.5) * STEP
      found.push(rows ? { x: across, y: heads[1] - 11, level, rows } : { x: heads[0] - 11, y: across, level, rows })
    }
  }
  return found
}

export function drawHeads(pen: Pen, lens: Lens, areas: readonly Area[], theme: Theme): void {
  const { window, zoom, size, heads } = lens
  pen.save()
  pen.textAlign = 'center'
  pen.textBaseline = 'middle'
  pen.font = '12px Inter, system-ui, sans-serif'
  const [wide, high] = heads
  pen.fillStyle = theme.head
  pen.fillRect(0, 0, size[0], high)
  pen.fillRect(0, 0, wide, size[1])
  const top = window.headings ? high - HEAD_HEIGHT : high
  const left = window.outline?.rows.levels ? (window.outline.rows.levels + 1) * STEP + 4 : 0
  const strip = (rows: boolean, frozen: boolean) => {
    const edge = window.frozen[rows ? 0 : 1]
    pen.save()
    pen.beginPath()
    const from = (rows ? high : wide) + (frozen ? 0 : edge * zoom)
    const length = frozen ? edge * zoom : size[rows ? 1 : 0] - from
    if (rows) pen.rect(0, from, wide, length)
    else pen.rect(from, 0, length, high)
    pen.clip()
    for (const [index, start, long] of rows ? window.rows : window.cols) {
      if (start < edge !== frozen) continue
      const at = Math.round(rows ? shownY(lens, start) : shownX(lens, start))
      const end = Math.round(rows ? shownY(lens, start) + long * zoom : shownX(lens, start) + long * zoom)
      const on = marked(areas, index, rows)
      if (rows) head(pen, theme, on, String(index + 1), left, at, wide - left, end - at, true)
      else head(pen, theme, on, letters(index), at, top, end - at, HEAD_HEIGHT, false)
    }
    pen.restore()
  }
  if (window.headings) for (const rows of [true, false]) for (const frozen of [false, true]) strip(rows, frozen)
  pen.fillStyle = theme.head
  pen.fillRect(0, 0, wide, high)
  pen.fillStyle = theme.line
  pen.fillRect(0, high - 1, size[0], 1)
  pen.fillRect(wide - 1, 0, 1, size[1])
  if (window.headings) {
    pen.beginPath()
    pen.moveTo(wide - 5, high - 5)
    pen.lineTo(wide - 16, high - 5)
    pen.lineTo(wide - 5, high - 16)
    pen.fill()
  }
  brackets(pen, lens, theme)
  pen.fillStyle = theme.dark ? '#6b6b75' : '#a3a3ab'
  pen.font = '10px Inter, system-ui, sans-serif'
  for (const { x, y, level } of levelButtons(lens)) {
    pen.strokeRect(Math.round(x) - 5.5, Math.round(y) - 5.5, 11, 11)
    pen.fillText(String(level), x, y + 0.5)
  }
  pen.restore()
}
