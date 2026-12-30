import { preorder, type Seat } from '../../page/shared/chart.ts'
import { layout, type Drawing } from '../tree/layout.ts'

export type Room = { width: number; height: number }
export type Block = { drawing: Drawing; x: number; y: number }
export type Sheet = { blocks: Block[]; scale: number; width: number; height: number }
export type Book = { sheets: Sheet[]; pageOf: Map<number, number>; cameFrom: Map<number, number> }

export const SMALLEST = 0.56
export const LARGEST = 0.85
const GAP = 40
const MOST_AT_ONCE = 300

const drawn = (top: Seat, open: ReadonlySet<number>): Drawing => layout(preorder([top], (seat) => open.has(seat.id)), open)

const fits = ({ width, height }: Room, room: Room): boolean => width <= room.width && height <= room.height

const mayOpen = (top: Seat, levels: number) => (seat: Seat): boolean => seat.team.length > 0 && (levels === 0 || seat.depth - top.depth < levels - 1)

function whole(top: Seat, levels: number): Drawing {
  const may = mayOpen(top, levels)
  return drawn(top, new Set(preorder([top], may).filter(may).map((seat) => seat.id)))
}

function shared(top: Seat, room: Room, open: ReadonlySet<number>): Seat[] {
  for (let of = 2; of < top.team.length; of += 1) {
    const each = Math.ceil(top.team.length / of)
    const parts = Array.from({ length: Math.ceil(top.team.length / each) }, (_, at) => ({ ...top, team: top.team.slice(at * each, (at + 1) * each) }))
    if (parts.every((part) => fits(drawn(part, open), room))) return parts
  }
  return [top]
}

function grown(top: Seat, levels: number, room: Room): { drawings: Drawing[]; later: Seat[] } {
  const may = mayOpen(top, levels)
  if (!may(top)) return { drawings: [drawn(top, new Set())], later: [] }
  if (top.below <= MOST_AT_ONCE || levels > 0) {
    const all = whole(top, levels)
    if (fits(all, room)) return { drawings: [all], later: [] }
  }
  const open = new Set([top.id])
  let best = drawn(top, open)
  const waiting = top.team.filter(may)
  if (!fits(best, room)) return { drawings: shared(top, room, open).map((part) => drawn(part, open)), later: waiting }
  const later: Seat[] = []
  let deepest = Number.POSITIVE_INFINITY
  for (let at = 0; at < waiting.length; at += 1) {
    const seat = waiting[at]
    if (!seat) continue
    if (seat.depth > deepest) {
      later.push(seat)
      continue
    }
    open.add(seat.id)
    const next = drawn(top, open)
    if (fits(next, room)) {
      best = next
      waiting.push(...seat.team.filter(may))
    } else {
      open.delete(seat.id)
      later.push(seat)
      deepest = Math.min(deepest, seat.depth)
    }
  }
  return { drawings: [best], later }
}

function shelves(room: Room): { put: (drawing: Drawing) => Block | null } {
  let [x, y, high] = [0, 0, 0]
  const put = (drawing: Drawing): Block | null => {
    if (x > 0 && x + drawing.width > room.width) [x, y, high] = [0, y + high + GAP, 0]
    if (y > 0 && y + drawing.height > room.height) return null
    const block = { drawing, x, y }
    x += drawing.width + GAP
    high = Math.max(high, drawing.height)
    return block
  }
  return { put }
}

function sheetOf(blocks: Block[], room: Room): Sheet {
  const width = Math.max(...blocks.map(({ x, drawing }) => x + drawing.width))
  const height = Math.max(...blocks.map(({ y, drawing }) => y + drawing.height))
  return { blocks, width, height, scale: Math.min(LARGEST, room.width / width, room.height / height) }
}

export function oneSheet(tops: readonly Seat[], levels: number, room: Room): Sheet {
  const drawings = tops.map((top) => whole(top, levels))
  const area = drawings.reduce((sum, { width, height }) => sum + (width + GAP) * (height + GAP), 0)
  const wide = Math.max(Math.sqrt((area * room.width) / room.height), ...drawings.map(({ width }) => width))
  const shelf = shelves({ width: wide, height: Number.POSITIVE_INFINITY })
  return sheetOf(drawings.flatMap((drawing) => shelf.put(drawing) ?? []), room)
}

export function severalSheets(tops: readonly Seat[], levels: number, paper: Room): Book {
  const room = { width: paper.width / SMALLEST, height: paper.height / SMALLEST }
  const book: Book = { sheets: [], pageOf: new Map(), cameFrom: new Map() }
  const waiting = [...tops]
  let blocks: Block[] = []
  let shelf = shelves(room)
  const turn = () => {
    if (blocks.length > 0) book.sheets.push(sheetOf(blocks, paper))
    blocks = []
    shelf = shelves(room)
  }
  const put = (drawing: Drawing, top: Seat) => {
    let block = shelf.put(drawing)
    if (!block) {
      turn()
      block = shelf.put(drawing)
    }
    if (!block) return
    blocks.push(block)
    if (!book.pageOf.has(top.id)) book.pageOf.set(top.id, book.sheets.length + 1)
  }
  for (let at = 0; at < waiting.length; at += 1) {
    const top = waiting[at]
    if (!top) continue
    const { drawings, later } = grown(top, levels, room)
    if (later.length > 0) turn()
    for (const drawing of drawings) put(drawing, top)
    for (const seat of later) book.cameFrom.set(seat.id, book.pageOf.get(top.id) ?? 1)
    waiting.push(...later)
    if (later.length > 0) turn()
  }
  turn()
  return book
}
