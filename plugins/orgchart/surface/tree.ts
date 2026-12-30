import '@a-cloud/ui/surface.css'
import './tree/tree.css'
import { chartOf, type Columns } from '../page/shared/chart.ts'
import { gatheringOf } from '../page/shared/parts.ts'
import { READABLE } from './tree/camera.ts'
import { openAtFirst } from './tree/first.ts'
import { listenKeys } from './tree/keys.ts'
import type { Area } from './tree/kinds.ts'
import { itemsFor } from './tree/menu.ts'
import { listen } from './tree/pointer.ts'
import { lookAround, shapeOf, whole, type Shape } from './tree/shape.ts'
import { stageOf, type Stage } from './tree/stage.ts'

function take(stage: Stage, shape: Shape, columns: Columns): void {
  const { surface, board, camera } = stage
  const isFirst = board.chart.seats.length === 0
  const before = shape.placeOf(board.chosen) ?? shape.placeOf(board.focus)
  board.chart = chartOf(columns)
  const lead = before && board.chart.byId.get(before.seat.id)?.lead
  const anchor = lead && lead.id !== before.seat.lead?.id ? (shape.placeOf(lead.id) ?? before) : before
  if (isFirst) {
    camera.measure()
    board.open = openAtFirst(board.chart, camera.width)
    shape.arrange(undefined)
    camera.fit(true)
    const top = shape.placeOf(board.focus)
    if (camera.scale < READABLE && top) camera.show(top, 'top', true)
    if (board.chosen !== null) shape.reveal(board.chosen, 'middle')
  } else shape.arrange(anchor)
  surface.send('drawn', board.chart.seats.length)
}

function hear(stage: Stage, shape: Shape): void {
  const { surface, view, world, board, camera, cards, soon } = stage
  const gather = gatheringOf((text) => take(stage, shape, JSON.parse(text)))
  surface.onMessage(({ type, data }) => {
    if (type === 'part') gather(data)
    if (type !== 'show') return
    const id = typeof data === 'number' ? data : null
    board.chosen = id
    if (id !== null) shape.reveal(id)
    soon()
  })
  surface.onFocus(() => (board.focus === null ? undefined : cards.of(board.focus)?.focus({ preventScroll: true })))
  world.addEventListener('focusin', ({ target }) => {
    const id = target instanceof HTMLElement ? Number(target.dataset.seat) : NaN
    if (!board.drawing.at.has(id) || board.focus === id) return
    board.focus = id
    soon()
  })
  new ResizeObserver(() => {
    camera.measure()
    const place = shape.placeOf(board.chosen)
    if (place) camera.show(place)
    soon()
  }).observe(view)
}

function handle(stage: Stage, shape: Shape): void {
  const { surface, view, world, board, camera, cards } = stage
  const focus = (id: number) => {
    board.focus = id
    const place = shape.placeOf(id)
    if (place) camera.show(place)
    stage.paint()
    cards.of(id)?.focus({ preventScroll: true })
  }
  const press = (id: number) => {
    board.chosen = id
    board.focus = id
    if (camera.scale < 0.45) shape.reveal(id)
    stage.soon()
    surface.send('open', id)
  }
  const menu = async (id: number, event: MouseEvent) => {
    const seat = board.chart.byId.get(id)
    if (!seat) return
    const picked = await surface.menu(itemsFor(surface.data, seat), { at: event, label: seat.label })
    if (picked === 'open') press(id)
    else if (picked === 'around') lookAround(stage, shape, id)
    else if (picked !== null) surface.send(picked, id)
  }
  const mark = (target: number | null, lifted: number | null) => {
    for (const element of world.querySelectorAll('.target, .lifted')) element.classList.remove('target', 'lifted')
    if (target !== null) cards.of(target)?.classList.add('target')
    if (lifted !== null) cards.of(lifted)?.classList.add('lifted')
  }
  const move = (seat: { id: number }, lead: { id: number }) => surface.send('move', { seat: seat.id, lead: lead.id })
  listen(stage, { press, toggle: shape.toggle, menu: (id, event) => void menu(id, event), mark, move })
  listenKeys(view, board, { focus, toggle: shape.toggle, press, openBeside: shape.openBeside, send: (type, id) => surface.send(type, id), zoom: camera.zoom, fit: camera.fit })
}

export default function draw(surface: Area): void {
  const stage = stageOf(surface, (id) => doings[id]?.())
  const { board, camera } = stage
  const shape = shapeOf(stage)
  const doings: Record<string, () => void> = {
    around: () => lookAround(stage, shape, board.around === null ? (board.chosen ?? board.focus) : null),
    openAll: () => whole(stage, shape, true),
    closeAll: () => whole(stage, shape, false),
    in: () => camera.zoom(1.25),
    out: () => camera.zoom(0.8),
    fit: () => camera.fit(),
  }
  handle(stage, shape)
  hear(stage, shape)
  camera.measure()
  surface.send('ready')
}
