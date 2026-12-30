import type { Seat } from '../../page/shared/chart.ts'
import { isBelow } from '../../page/shared/chart.ts'
import type { Camera } from './camera.ts'
import type { Stage } from './stage.ts'
import { fill, mayLead, mayMove, type Board } from './kinds.ts'
import { CARD, type Placed } from './layout.ts'

export type Doing = { press: (id: number) => void; toggle: (id: number) => void; menu: (id: number, event: MouseEvent) => void; move: (seat: Seat, lead: Seat) => void; mark: (id: number | null, lifted: number | null) => void }
type Point = { x: number; y: number }
type Drag = { seat: Seat; ghost: HTMLElement; lead: Seat | null }
type Dragging = { isOn: () => boolean; lift: (seat: Seat) => void; steer: (point: Point) => void; drop: () => Drag | null }

const FAR_ENOUGH = 6
const EDGE = 44
const SPEED = 14

export function underPoint(board: Board, camera: Camera, point: Point): Placed | undefined {
  const { x, y } = camera.toWorld(point.x, point.y)
  return board.drawing.places.find((one) => x >= one.x && x <= one.x + CARD.width && y >= one.y && y <= one.y + CARD.height)
}

function draggingOf({ surface, view, board, camera }: Stage, doing: Doing, pointers: Map<number, Point>): Dragging {
  let drag: Drag | null = null
  const steer = (point: Point) => {
    if (!drag) return
    const { seat, ghost } = drag
    const target = underPoint(board, camera, point)?.seat
    const lead = target ? (board.chart.byId.get(target.id) ?? null) : null
    const isPossible = lead !== null && lead !== seat.lead && mayLead(surface.data, lead) && !isBelow(lead, seat)
    drag.lead = isPossible ? lead : null
    const words = drag.lead ? fill(surface.data.texts.moveTo, { name: seat.label, lead: drag.lead.label }) : seat.label
    ghost.textContent = words
    ghost.classList.toggle('refused', lead !== null && lead !== seat && !isPossible)
    ghost.style.left = `${Math.min(point.x + 14, camera.width - 270)}px`
    ghost.style.top = `${point.y + 14}px`
    doing.mark(drag.lead?.id ?? null, seat.id)
  }
  const drift = () => {
    const [point] = pointers.values()
    if (!drag || !point) return
    const push = (at: number, room: number) => (at < EDGE ? SPEED : at > room - EDGE ? -SPEED : 0)
    const [x, y] = [push(point.x, camera.width), push(point.y, camera.height)]
    if (x !== 0 || y !== 0) {
      camera.pan(x, y)
      steer(point)
    }
    requestAnimationFrame(drift)
  }
  const lift = (seat: Seat) => {
    const ghost = document.createElement('div')
    ghost.className = 'ghost'
    document.body.append(ghost)
    drag = { seat, ghost, lead: null }
    requestAnimationFrame(drift)
  }
  const drop = () => {
    const last = drag
    last?.ghost.remove()
    drag = null
    view.classList.remove('panning')
    doing.mark(null, null)
    return last
  }
  return { isOn: () => drag !== null, lift, steer, drop }
}

function pinch(camera: Camera, pointers: Map<number, Point>, event: PointerEvent, before: Point): void {
  const other = [...pointers].find(([id]) => id !== event.pointerId)?.[1]
  if (!other) return
  const wide = (one: Point) => Math.hypot(one.x - other.x, one.y - other.y)
  const now = { x: event.clientX, y: event.clientY }
  camera.zoom(wide(now) / Math.max(1, wide(before)), (now.x + other.x) / 2, (now.y + other.y) / 2)
  camera.pan((now.x - before.x) / 2, (now.y - before.y) / 2)
}

function listenPointers(stage: Stage, doing: Doing): { wasMoved: () => boolean } {
  const { surface, view, board, camera } = stage
  const pointers = new Map<number, Point>()
  const dragging = draggingOf(stage, doing, pointers)
  let start: Point | null = null
  let pressed: Seat | null = null
  let isMoved = false
  view.addEventListener('pointerdown', (event) => {
    if (event.button !== 0 || (event.target instanceof Element && event.target.closest('.toggle'))) return
    pointers.set(event.pointerId, { x: event.clientX, y: event.clientY })
    isMoved = pointers.size > 1
    start = { x: event.clientX, y: event.clientY }
    const found = underPoint(board, camera, start)?.seat
    pressed = found ? (board.chart.byId.get(found.id) ?? null) : null
  })
  addEventListener('pointermove', (event) => {
    const before = pointers.get(event.pointerId)
    if (!before || !start) return
    const now = { x: event.clientX, y: event.clientY }
    if (!isMoved && Math.hypot(now.x - start.x, now.y - start.y) < FAR_ENOUGH) return
    if (!isMoved) {
      isMoved = true
      view.setPointerCapture(event.pointerId)
      if (pressed && event.pointerType !== 'touch' && mayMove(surface.data, pressed)) dragging.lift(pressed)
      else view.classList.add('panning')
    }
    pointers.set(event.pointerId, now)
    if (dragging.isOn()) dragging.steer(now)
    else if (pointers.size > 1) pinch(camera, pointers, event, before)
    else camera.pan(now.x - before.x, now.y - before.y)
  })
  addEventListener('pointerup', (event) => {
    if (!pointers.delete(event.pointerId)) return
    const last = dragging.isOn() ? dragging.drop() : null
    if (last?.lead) doing.move(last.seat, last.lead)
    if (pointers.size === 0) view.classList.remove('panning')
  })
  addEventListener('pointercancel', (event) => {
    pointers.delete(event.pointerId)
    dragging.drop()
  })
  addEventListener('keydown', (event) => {
    if (event.key !== 'Escape' || !dragging.isOn()) return
    event.preventDefault()
    pointers.clear()
    dragging.drop()
  })
  return { wasMoved: () => isMoved }
}

export function listen(stage: Stage, doing: Doing): void {
  const { surface, view, board, camera } = stage
  const { wasMoved } = listenPointers(stage, doing)
  view.addEventListener('click', (event) => {
    if (!(event.target instanceof Element)) return
    const toggle = event.target.closest('.toggle')
    const card = toggle?.closest<HTMLElement>('.seat')
    if (card) doing.toggle(Number(card.dataset.seat))
    else if (!wasMoved()) {
      const found = underPoint(board, camera, { x: event.clientX, y: event.clientY })
      if (found) doing.press(found.seat.id)
    }
  })
  const ask = (event: MouseEvent) => {
    const found = underPoint(board, camera, { x: event.clientX, y: event.clientY })
    if (found) doing.menu(found.seat.id, event)
  }
  view.addEventListener('contextmenu', (event) => {
    event.preventDefault()
    ask(event)
  })
  surface.onHold(view, ask)
  view.addEventListener(
    'wheel',
    (event) => {
      event.preventDefault()
      const lines = event.deltaMode === 1 ? 16 : 1
      if (event.ctrlKey || event.metaKey) camera.zoom(Math.exp(-event.deltaY * lines * 0.004), event.clientX, event.clientY)
      else if (event.shiftKey && event.deltaX === 0) camera.pan(-event.deltaY * lines, 0)
      else camera.pan(-event.deltaX * lines, -event.deltaY * lines)
    },
    { passive: false },
  )
}
