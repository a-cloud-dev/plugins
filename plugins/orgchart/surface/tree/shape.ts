import { above, around, preorder } from '../../page/shared/chart.ts'
import { READABLE, type Mode } from './camera.ts'
import { layout, type Placed } from './layout.ts'
import type { Stage } from './stage.ts'

export type Shape = {
  placeOf: (id: number | null) => Placed | undefined
  arrange: (anchor: Placed | undefined) => void
  toggle: (id: number) => void
  reveal: (id: number, mode?: Mode) => void
  openBeside: (id: number) => void
  leaveAround: () => void
}

export function shapeOf({ board, camera, soon }: Stage): Shape {
  const placeOf: Shape['placeOf'] = (id) => (id === null ? undefined : board.drawing.at.get(id))
  const leaveAround = () => {
    if (board.around === null) return
    board.around = null
    board.open = board.before
  }
  const arrange: Shape['arrange'] = (anchor) => {
    const person = board.around === null ? undefined : board.chart.byId.get(board.around)
    if (!person) leaveAround()
    board.tops = person ? around(person) : board.chart.tops
    board.drawing = layout(board.tops.flatMap((top) => preorder([top], (seat) => board.open.has(seat.id))), board.open)
    if (board.focus === null || !board.drawing.at.has(board.focus)) board.focus = board.tops[0]?.id ?? null
    const now = anchor && board.drawing.at.get(anchor.seat.id)
    if (now && anchor) camera.pan((anchor.x - now.x) * camera.scale, (anchor.y - now.y) * camera.scale)
    soon()
  }
  const toggle = (id: number) => {
    if (board.open.has(id)) board.open.delete(id)
    else board.open.add(id)
    arrange(placeOf(id))
  }
  const reveal: Shape['reveal'] = (id, mode = 'near') => {
    const seat = board.chart.byId.get(id)
    if (!seat) return
    if (board.around !== null && !board.drawing.at.has(id)) leaveAround()
    for (const lead of above(seat)) board.open.add(lead.id)
    arrange(placeOf(board.focus))
    board.focus = id
    const place = placeOf(id)
    if (place) camera.show(place, mode)
  }
  const openBeside = (id: number) => {
    for (const seat of board.chart.byId.get(id)?.lead?.team ?? board.chart.tops) board.open.add(seat.id)
    arrange(placeOf(id))
  }
  return { placeOf, arrange, toggle, reveal, openBeside, leaveAround }
}

export function lookAround({ board, camera }: Stage, shape: Shape, id: number | null): void {
  const seat = id === null ? undefined : board.chart.byId.get(id)
  if (seat) {
    if (board.around === null) board.before = board.open
    board.around = seat.id
    board.open = new Set([...above(seat), seat].map((one) => one.id))
  } else shape.leaveAround()
  shape.arrange(undefined)
  if (seat) camera.fit()
  const place = shape.placeOf(id ?? board.chosen ?? board.focus)
  if (place && (!seat || camera.scale < READABLE)) camera.show(place, 'middle')
}

export function whole({ board, camera }: Stage, shape: Shape, isOpen: boolean): void {
  shape.leaveAround()
  const open = isOpen ? board.chart.seats.filter((seat) => seat.team.length > 0) : board.chart.tops
  board.open = new Set(open.map((seat) => seat.id))
  shape.arrange(undefined)
  camera.fit()
}
