import '@a-cloud/ui/surface.css'
import './tree/tree.css'
import { above, around, chartOf, preorder, type Columns, type Seat } from '../page/shared/chart.ts'
import { gatheringOf } from '../page/shared/parts.ts'
import { cameraOf, READABLE, type Mode } from './tree/camera.ts'
import { cardsIn, stripe } from './tree/cards.ts'
import type { Area, Board } from './tree/kinds.ts'
import { mayMove, mayLead } from './tree/kinds.ts'
import { listenKeys } from './tree/keys.ts'
import { openAtFirst } from './tree/first.ts'
import { layout, type Placed } from './tree/layout.ts'
import { drawLines, type Look } from './tree/lines.ts'
import { listen } from './tree/pointer.ts'
import { toolsIn } from './tree/tools.ts'

const NOTHING: Columns = { ids: [], leads: [], seconds: [], names: [], titles: [], departments: [], places: [], roles: [], words: [], mine: [] }

const add = <Name extends keyof HTMLElementTagNameMap>(name: Name, className: string, to: HTMLElement) => {
  const element = document.createElement(name)
  element.className = className
  to.append(element)
  return element
}

function lookOf(view: HTMLElement): Look {
  const probe = add('i', '', view)
  const known = new Map<string, string>()
  const read = (colour: string) => {
    probe.style.color = colour
    return getComputedStyle(probe).color
  }
  const stripeOf = (department: string) => {
    const colour = known.get(department) ?? read(stripe(department))
    known.set(department, colour)
    return colour
  }
  return { line: read('color-mix(in srgb, var(--muted-foreground) 55%, transparent)'), card: read('color-mix(in srgb, var(--muted-foreground) 28%, var(--background))'), strong: read('var(--primary)'), stripe: stripeOf }
}

export default function draw(surface: Area): void {
  const view = add('div', 'view', document.body)
  view.setAttribute('role', 'tree')
  view.setAttribute('aria-label', surface.data.texts.tree ?? '')
  const canvas = add('canvas', '', view)
  const world = add('div', 'world', view)
  world.setAttribute('role', 'none')
  const board: Board = { chart: chartOf(NOTHING), open: new Set(), around: null, tops: [], drawing: layout([], new Set()), focus: null, chosen: surface.data.at }
  let look = lookOf(view)
  let frame = 0
  const paint = () => {
    frame = 0
    world.style.transform = `translate(${camera.x}px, ${camera.y}px) scale(${camera.scale})`
    cards.draw(board, camera, surface.data.texts)
    drawLines(canvas, camera, board.drawing, look, board.chosen === null ? undefined : board.drawing.at.get(board.chosen))
    tools.tell(camera.scale, board.around !== null)
  }
  const soon = () => {
    if (frame === 0) frame = requestAnimationFrame(paint)
  }
  const camera = cameraOf(view, () => board.drawing, soon)
  const cards = cardsIn(world)

  let openBefore = board.open
  const leaveAround = () => {
    if (board.around === null) return
    board.around = null
    board.open = openBefore
  }
  const arrange = (anchor: Placed | undefined) => {
    const person = board.around === null ? undefined : board.chart.byId.get(board.around)
    if (!person) leaveAround()
    board.tops = person ? around(person) : board.chart.tops
    board.drawing = layout(board.tops.flatMap((top) => preorder([top], (seat) => board.open.has(seat.id))), board.open)
    if (board.focus === null || !board.drawing.at.has(board.focus)) board.focus = board.tops[0]?.id ?? null
    const now = anchor && board.drawing.at.get(anchor.seat.id)
    if (now && anchor) camera.pan((anchor.x - now.x) * camera.scale, (anchor.y - now.y) * camera.scale)
    soon()
  }
  const placeOf = (id: number | null) => (id === null ? undefined : board.drawing.at.get(id))
  const focus = (id: number) => {
    board.focus = id
    const place = placeOf(id)
    if (place) camera.show(place)
    paint()
    cards.of(id)?.focus({ preventScroll: true })
  }
  const toggle = (id: number, isOpen = !board.open.has(id)) => {
    if (isOpen) board.open.add(id)
    else board.open.delete(id)
    arrange(placeOf(id))
  }
  const reveal = (id: number, mode: Mode = 'near') => {
    const seat = board.chart.byId.get(id)
    if (!seat) return
    if (board.around !== null && !board.drawing.at.has(id)) leaveAround()
    for (const lead of above(seat)) board.open.add(lead.id)
    arrange(placeOf(board.focus))
    board.focus = id
    const place = placeOf(id)
    if (place) camera.show(place, mode)
  }
  const press = (id: number) => {
    board.chosen = id
    board.focus = id
    if (camera.scale < 0.45) reveal(id)
    soon()
    surface.send('open', id)
  }
  const lookAround = (id: number | null) => {
    const seat = id === null ? undefined : board.chart.byId.get(id)
    if (seat) {
      if (board.around === null) openBefore = board.open
      board.around = seat.id
      board.open = new Set([...above(seat), seat].map((one) => one.id))
    } else leaveAround()
    arrange(undefined)
    if (seat) camera.fit()
    const place = placeOf(id ?? board.chosen ?? board.focus)
    if (place && (!seat || camera.scale < READABLE)) camera.show(place, 'middle')
  }
  const whole = (isOpen: boolean) => {
    leaveAround()
    board.open = isOpen ? new Set(board.chart.seats.filter((seat) => seat.team.length > 0).map((seat) => seat.id)) : new Set(board.chart.tops.map((seat) => seat.id))
    arrange(undefined)
    camera.fit()
  }
  const doings: Record<string, () => void> = {
    around: () => lookAround(board.around === null ? (board.chosen ?? board.focus) : null),
    openAll: () => whole(true),
    closeAll: () => whole(false),
    in: () => camera.zoom(1.25),
    out: () => camera.zoom(0.8),
    fit: () => camera.fit(),
  }
  const tools = toolsIn(document.body, surface.data.texts, (id) => doings[id]?.())
  const menu = async (id: number, event: MouseEvent) => {
    const { texts } = surface.data
    const seat = board.chart.byId.get(id)
    if (!seat) return
    const canMove = mayMove(surface.data, seat)
    const label = (key: string) => texts[key] ?? key
    const picked = await surface.menu(
      [
        { id: 'open', label: label('card'), keys: 'enter' },
        { id: 'around', label: label('around') },
        ...(canMove ? [{ id: 'edit', label: label('edit'), keys: 'e' }, { id: 'moveTo', label: label('moveTo.menu'), keys: 'm' }] : []),
        ...(mayLead(surface.data, seat) ? [{ id: 'add', label: label('add'), keys: 'n' }] : []),
        ...(seat.team.length > 0 ? [{ id: 'export', label: label('export') }] : []),
      ],
      { at: event, label: seat.label },
    )
    if (picked === 'open') press(id)
    else if (picked === 'around') lookAround(id)
    else if (picked !== null) surface.send(picked, id)
  }
  const mark = (target: number | null, lifted: number | null) => {
    for (const element of world.querySelectorAll('.target, .lifted')) element.classList.remove('target', 'lifted')
    if (target !== null) cards.of(target)?.classList.add('target')
    if (lifted !== null) cards.of(lifted)?.classList.add('lifted')
  }
  const openBeside = (id: number) => {
    for (const seat of board.chart.byId.get(id)?.lead?.team ?? board.chart.tops) board.open.add(seat.id)
    arrange(placeOf(id))
  }
  listen(surface, view, board, camera, { press, toggle, menu: (id, event) => void menu(id, event), mark, move: (seat, lead) => surface.send('move', { seat: seat.id, lead: lead.id }) })
  listenKeys(view, board, { focus, toggle, press, openBeside, send: (type, id) => surface.send(type, id), zoom: camera.zoom, fit: camera.fit })

  world.addEventListener('focusin', ({ target }) => {
    const id = target instanceof HTMLElement ? Number(target.dataset.seat) : NaN
    if (!board.drawing.at.has(id) || board.focus === id) return
    board.focus = id
    soon()
  })

  const take = (columns: Columns) => {
    const isFirst = board.chart.seats.length === 0
    const before = placeOf(board.chosen) ?? placeOf(board.focus)
    board.chart = chartOf(columns)
    const lead = before && board.chart.byId.get(before.seat.id)?.lead
    const anchor = lead && lead.id !== before.seat.lead?.id ? (placeOf(lead.id) ?? before) : before
    if (isFirst) {
      camera.measure()
      board.open = openAtFirst(board.chart, camera.width)
      arrange(undefined)
      camera.fit(true)
      const top = placeOf(board.focus)
      if (camera.scale < READABLE && top) camera.show(top, 'top', true)
      if (board.chosen !== null) reveal(board.chosen, 'middle')
    } else arrange(anchor)
    surface.send('drawn', board.chart.seats.length)
  }
  const gather = gatheringOf((text) => take(JSON.parse(text)))
  surface.onMessage(({ type, data }) => {
    if (type === 'part') gather(data)
    if (type !== 'show') return
    const id = typeof data === 'number' ? data : null
    board.chosen = id
    if (id !== null) reveal(id)
    soon()
  })
  surface.onTheme(() => {
    look = lookOf(view)
    cards.clear()
    soon()
  })
  surface.onFocus(() => (board.focus === null ? undefined : cards.of(board.focus)?.focus({ preventScroll: true })))
  new ResizeObserver(() => {
    camera.measure()
    const place = placeOf(board.chosen)
    if (place) camera.show(place)
    soon()
  }).observe(view)
  camera.measure()
  surface.send('ready')
}
