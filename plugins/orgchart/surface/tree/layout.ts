import type { Seat } from '../../page/shared/chart.ts'

export const CARD = { width: 216, height: 62 }
const UNIT = 38
const LEVEL = 3
const STEP = 2
const GAP = 20
const INDENT = 22
const STACKED_FROM = 4
const IN_COLUMN = 8

export type Placed = { seat: Seat; x: number; y: number; isOpen: boolean }
export type Bend = { x: number; from: number; to: number; ticks: { x: number; y: number }[] }
export type Lines = { x: number; top: number; bus: number; left: number; right: number; bottom: number; drops: number[]; bends: Bend[] }
export type Drawing = { places: Placed[]; lines: Lines[]; at: Map<number, Placed>; width: number; height: number }

type Shape = { left: number[]; right: number[] }
type Branch = Shape & { seat: Seat; isOpen: boolean; parts: Part[] }
type Stack = Shape & { stacked: Seat[]; columns: number }
type Part = { shift: number; of: Branch | Stack }

const HALF = CARD.width / 2

function stackOf(seats: Seat[]): Stack {
  const columns = Math.ceil(seats.length / Math.max(IN_COLUMN, Math.ceil(Math.sqrt(seats.length * 2))))
  const rows = Math.ceil(seats.length / columns)
  const width = columns * (CARD.width + INDENT + GAP) - GAP
  const units = rows * STEP
  return { stacked: seats, columns, left: Array.from({ length: units }, () => 0), right: Array.from({ length: units }, () => width) }
}

function join(parts: Part[], next: Branch | Stack, whole: Shape): void {
  let shift = 0
  if (parts.length === 0) shift = -(next.left[0] ?? 0)
  else {
    shift = Number.NEGATIVE_INFINITY
    const rows = Math.min(next.left.length, whole.right.length)
    for (let row = 0; row < rows; row += 1) shift = Math.max(shift, (whole.right[row] ?? 0) - (next.left[row] ?? 0) + GAP)
  }
  for (let row = 0; row < next.left.length; row += 1) {
    if (row >= whole.left.length) whole.left.push((next.left[row] ?? 0) + shift)
    whole.right[row] = (next.right[row] ?? 0) + shift
  }
  parts.push({ shift, of: next })
}

const middleOf = ({ shift, of }: Part) => ('seat' in of ? shift : shift + (of.right[0] ?? 0) / 2)

function branchOf(seat: Seat, isOpen: boolean, made: Map<Seat, Branch>, openSeats: ReadonlySet<number>): Branch {
  const parts: Part[] = []
  const whole: Shape = { left: [], right: [] }
  if (isOpen) {
    const isSmall = (one: Seat) => one.team.length === 0 || !openSeats.has(one.id)
    const small = seat.team.filter(isSmall)
    const isStacked = small.length >= STACKED_FROM
    for (const one of seat.team) {
      const branch = made.get(one)
      if (branch && !(isStacked && isSmall(one))) join(parts, branch, whole)
      made.delete(one)
    }
    if (isStacked) join(parts, stackOf(small), whole)
  }
  const [first, last] = [parts[0], parts.at(-1)]
  const middle = first && last ? (middleOf(first) + middleOf(last)) / 2 : 0
  for (const part of parts) part.shift -= middle
  const own = Array.from({ length: LEVEL }, () => HALF)
  return {
    seat,
    isOpen,
    parts,
    left: [...own.map((half) => -half), ...whole.left.map((x) => x - middle)],
    right: [...own, ...whole.right.map((x) => x - middle)],
  }
}

function placeStack(stack: Stack, x: number, y: number, drawing: Drawing): Bend[] {
  const rows = Math.ceil(stack.stacked.length / stack.columns)
  const bends: Bend[] = []
  stack.stacked.forEach((seat, at) => {
    const column = Math.floor(at / rows)
    const left = x + column * (CARD.width + INDENT + GAP)
    const top = y + (at % rows) * STEP * UNIT
    const tick = { x: left + INDENT, y: top + CARD.height / 2 }
    drawing.places.push({ seat, x: tick.x, y: top, isOpen: false })
    const bend = bends[column] ?? { x: left + INDENT / 2, from: y, to: y, ticks: [] }
    bend.to = tick.y
    bend.ticks.push(tick)
    bends[column] = bend
  })
  return bends
}

type Waiting = { branch: Branch; x: number; y: number }

function place({ branch, x, y }: Waiting, waiting: Waiting[], drawing: Drawing): void {
  drawing.places.push({ seat: branch.seat, x: x - HALF, y, isOpen: branch.isOpen })
  if (branch.parts.length === 0) return
  const below = y + LEVEL * UNIT
  const bus = below - (LEVEL * UNIT - CARD.height) / 2
  const drops: number[] = []
  const bends: Bend[] = []
  for (const part of branch.parts) {
    if ('seat' in part.of) {
      drops.push(x + part.shift)
      waiting.push({ branch: part.of, x: x + part.shift, y: below })
    } else bends.push(...placeStack(part.of, x + part.shift, below, drawing).map((bend) => ({ ...bend, from: bus })))
  }
  const ends = [x, ...drops, ...bends.map((bend) => bend.x)]
  const bottom = Math.max(below, ...bends.map((bend) => bend.to))
  drawing.lines.push({ x, top: y + CARD.height, bus, left: Math.min(...ends), right: Math.max(...ends), bottom, drops, bends })
}

export function layout(order: readonly Seat[], openSeats: ReadonlySet<number>): Drawing {
  const made = new Map<Seat, Branch>()
  for (let at = order.length - 1; at >= 0; at -= 1) {
    const seat = order[at]
    if (seat) made.set(seat, branchOf(seat, seat.team.length > 0 && openSeats.has(seat.id), made, openSeats))
  }
  const parts: Part[] = []
  const whole: Shape = { left: [], right: [] }
  for (const branch of [...made.values()].reverse()) join(parts, branch, whole)
  const drawing: Drawing = { places: [], lines: [], at: new Map(), width: 0, height: 0 }
  const least = Math.min(0, ...whole.left)
  const waiting = parts.flatMap(({ shift, of }) => ('seat' in of ? [{ branch: of, x: shift - least, y: 0 }] : [])).reverse()
  for (let next = waiting.pop(); next; next = waiting.pop()) place(next, waiting, drawing)
  drawing.width = whole.right.reduce((most, x) => Math.max(most, x), 0) - least
  drawing.height = whole.left.length * UNIT
  for (const one of drawing.places) drawing.at.set(one.seat.id, one)
  drawing.places = order.flatMap(({ id }) => drawing.at.get(id) ?? [])
  return drawing
}
