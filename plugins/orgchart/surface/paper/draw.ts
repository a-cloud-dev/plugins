import type { Seat } from '../../page/shared/chart.ts'
import { CARD, type Lines, type Placed } from '../tree/layout.ts'
import { cut, wide, type Pen } from './pen.ts'
import type { Block, Book, Sheet } from './sheets.ts'

export type Texts = { open: string; goesOn: string; from: string; page: string }
export type Head = { title: string; day: string }
export type Paper = { width: number; height: number }
export type Print = { texts: Texts; stripe: (department: string) => string; book: Pick<Book, 'pageOf' | 'cameFrom'>; page: number }

export const MARGIN = 28
export const HEAD = 34
export const FOOT = 20
const INK = '#18181b'
const QUIET = '#52525b'
const LINE = '#a1a1aa'
const EDGE = '#d4d4d8'
const WHITE = '#ffffff'

export const roomOf = ({ width, height }: Paper) => ({ width: width - 2 * MARGIN, height: height - 2 * MARGIN - HEAD - FOOT })

export const filled = (text: string, values: Record<string, string | number>): string => Object.entries(values).reduce((all, [key, value]) => all.replaceAll(`{${key}}`, String(value)), text)

type Spot = { x: number; y: number; scale: number }

function linesOf(one: Lines, { x, y, scale }: Spot): number[][] {
  const drop = one.bus - one.top
  const all = [
    [one.x, one.top, one.x, one.bus],
    [one.left, one.bus, one.right, one.bus],
    ...one.drops.map((at) => [at, one.bus, at, one.bus + drop]),
    ...one.bends.flatMap((bend) => [[bend.x, bend.from, bend.x, bend.to], ...bend.ticks.map((tick) => [bend.x, tick.y, tick.x, tick.y])]),
  ]
  return all.map((part) => part.map((value, at) => value * scale + (at % 2 === 0 ? x : y)))
}

function badge(pen: Pen, text: string, x: number, y: number, scale: number): void {
  const size = 9.5 * scale
  const width = wide(text, size, true) + 12 * scale
  pen.box({ x: x - width / 2, y: y - 8 * scale, width, height: 16 * scale, round: 8 * scale, fill: WHITE, line: LINE })
  pen.words({ x, y: y + size * 0.35, size, text, bold: true, colour: QUIET, align: 'middle' })
}

function noteOf(seat: Seat, isOpen: boolean, { book, texts, page }: Print): string {
  if (isOpen || seat.team.length === 0) return ''
  const later = book.pageOf.get(seat.id)
  return later === undefined || later === page ? String(seat.below) : filled(texts.goesOn, { n: seat.below, page: later })
}

function card(pen: Pen, { seat, x, y, isOpen }: Placed, spot: Spot, print: Print): void {
  const { scale } = spot
  const [left, top] = [spot.x + x * scale, spot.y + y * scale]
  const isVacant = seat.people.length === 0
  pen.box({ x: left, y: top, width: CARD.width * scale, height: CARD.height * scale, round: 8 * scale, fill: WHITE, line: isVacant ? LINE : EDGE, dashed: isVacant })
  if (seat.department !== '') pen.bar(left, top + 8 * scale, 4 * scale, (CARD.height - 16) * scale, print.stripe(seat.department))
  const most = (CARD.width - 24) * scale
  const under = isVacant ? print.texts.open : seat.title
  const rows = [
    { text: seat.label, size: 13, bold: true, colour: INK },
    { text: under, size: 11, bold: false, colour: QUIET },
    { text: seat.department, size: 9.5, bold: false, colour: QUIET },
  ].filter(({ text }) => text !== '')
  let line = top + (CARD.height / 2 - (rows.length - 1) * 7.5 + 4) * scale
  for (const { text, size, bold, colour } of rows) {
    pen.words({ x: left + 14 * scale, y: line, size: size * scale, text: cut(text, size * scale, most, bold), bold, colour })
    line += 15 * scale
  }
  const note = noteOf(seat, isOpen, print)
  if (note !== '') badge(pen, note, left + (CARD.width / 2) * scale, top + CARD.height * scale, scale)
}

function block(pen: Pen, { drawing, x, y }: Block, origin: Spot, print: Print): void {
  const spot = { scale: origin.scale, x: origin.x + x * origin.scale, y: origin.y + y * origin.scale }
  for (const one of drawing.lines) pen.lines(linesOf(one, spot), Math.max(0.5, 1.3 * spot.scale), LINE)
  for (const one of drawing.places) card(pen, one, spot, print)
  const top = drawing.places[0]
  const from = top && print.book.cameFrom.get(top.seat.id)
  if (top && from !== undefined) badge(pen, filled(print.texts.from, { page: from }), spot.x + (top.x + CARD.width / 2) * spot.scale, spot.y + (top.y - 9) * spot.scale, spot.scale)
}

export function drawBlocks(pen: Pen, sheet: Sheet, at: Spot, print: Print): void {
  for (const one of sheet.blocks) block(pen, one, at, print)
}

export function drawPage(pen: Pen, sheet: Sheet, paper: Paper, head: Head, print: Print, of: number): void {
  pen.bar(0, 0, paper.width, paper.height, WHITE)
  const right = paper.width - MARGIN
  const day = wide(head.day, 9)
  pen.words({ x: MARGIN, y: MARGIN + 12, size: 14, text: cut(head.title, 14, right - MARGIN - day - 20, true), bold: true, colour: INK })
  pen.words({ x: right, y: MARGIN + 12, size: 9, text: head.day, colour: QUIET, align: 'end' })
  const room = roomOf(paper)
  const x = MARGIN + Math.max(0, (room.width - sheet.width * sheet.scale) / 2)
  drawBlocks(pen, sheet, { x, y: MARGIN + HEAD, scale: sheet.scale }, print)
  if (of > 1) pen.words({ x: right, y: paper.height - MARGIN, size: 9, text: filled(print.texts.page, { page: print.page, of }), colour: QUIET, align: 'end' })
}
