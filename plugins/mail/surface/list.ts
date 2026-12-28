import '@a-cloud/ui/surface.css'
import './look.css'
import './list.css'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { hearHold } from './list/hold.ts'
import { askNear, blank, learn, type Known } from './list/known.ts'
import { hearMenu } from './list/menu.ts'
import { isKey } from './list/parts.ts'
import { drawRow, heading } from './list/row.ts'
import { standAgain, telling } from './list/stand.ts'
import { swipes } from './list/swipe.ts'
import type { ListData, ListRow, Tell } from './list/types.ts'

const NARROW = 620
const NEAR_END = 600

function keep(row: HTMLElement | undefined): void {
  row?.scrollIntoView({ block: 'nearest' })
}

type Shown = Map<string, { print: string; line: HTMLLIElement }>

const print = (data: ListData, id: string, row: ListRow | undefined): string => {
  if (!row) return id
  return JSON.stringify([row, data.chosen.includes(row.id), data.current === row.id && [data.led], data.open === row.id, data.previews, data.marked, data.acts, data.swipe, data.words.star])
}

function linesOf(data: ListData, drawn: Shown, known: Known): HTMLElement[] {
  const lines: HTMLElement[] = []
  let section = ''
  for (const id of data.order) {
    const held = drawn.get(id)
    if (!held) continue
    const wanted = known.get(id)?.section ?? section
    if (wanted !== section) lines.push(heading(wanted, data))
    section = wanted
    lines.push(held.line)
  }
  if (!data.more && !data.end) return lines
  const end = document.createElement('li')
  end.className = 'end'
  end.textContent = data.more ? data.words.loading : data.end
  return [...lines, end]
}

function hearKeys(tell: Tell): void {
  addEventListener('keydown', (event) => {
    if (event.ctrlKey || event.metaKey || event.altKey) return
    if (event.key === ' ' && event.target instanceof HTMLElement && event.target.classList.contains('main')) {
      event.preventDefault()
      return tell('key', 'x')
    }
    if (!isKey(event)) return
    if (event.key.startsWith('Arrow') || event.key === 'Home' || event.key === 'End') event.preventDefault()
    tell('key', event.key)
  })
}

function comeBack(list: HTMLElement, current: () => HTMLElement | undefined): void {
  let isAway = false
  list.addEventListener('focusout', (event) => {
    isAway = event.relatedTarget === null
  })
  list.addEventListener('focusin', () => {
    isAway = false
  })
  addEventListener('focus', () => {
    if (isAway) current()?.querySelector<HTMLElement>('.main')?.focus({ preventScroll: true })
  })
}

function followWidth(): void {
  const size = () => document.documentElement.classList.toggle('narrow', innerWidth < NARROW)
  addEventListener('resize', size)
  size()
}

function drawRows(data: ListData, known: Known, shown: Shown, tell: Tell): Shown {
  const next: Shown = new Map()
  data.order.forEach((id) => {
    const row = known.get(id)
    const before = shown.get(id)
    const wanted = print(data, id, row)
    if (before?.print === wanted) return next.set(id, before)
    const line = row ? drawRow(row, data, tell) : blank(id)
    if (row && data.swipe) swipes(line, () => tell('act', { id, act: data.swipe }))
    before?.line.replaceWith(line)
    return next.set(id, { print: wanted, line })
  })
  return next
}

export default function draw(surface: SurfaceArea<ListData>): void {
  const list = document.createElement('ul')
  list.className = 'list'
  list.setAttribute('role', 'list')
  document.body.append(list)
  let shown: Shown = new Map()
  let known: Known = new Map()
  let asked = 0
  let current = ''
  const tell = telling(list, (type, data = '') => surface.send(type, data))

  const drawAll = (data: ListData) => {
    const focused = document.activeElement !== document.body
    known = learn(known, data)
    const next = drawRows(data, known, shown, tell)
    list.dataset.density = data.density
    const lines = linesOf(data, next, known)
    const place = list.scrollTop
    const same = lines.length === list.children.length && lines.every((line, at) => list.children[at] === line)
    if (!same) list.replaceChildren(...lines)
    list.scrollTop = place
    shown = next
    const line = next.get(data.current)?.line
    if (data.current !== current) keep(line)
    if (focused && data.current !== '') line?.querySelector<HTMLElement>('.main')?.focus({ preventScroll: true })
    current = data.current
    look()
  }

  const look = () => {
    const { order, more } = surface.data
    askNear(list, surface.data, tell)
    if (!more || asked === order.length) return
    if (list.scrollHeight - list.scrollTop - list.clientHeight > NEAR_END) return
    asked = order.length
    tell('more')
  }

  list.addEventListener('scroll', look, { passive: true })
  list.addEventListener('focusin', (event) => {
    if (!surface.data.led && event.target instanceof Element && event.target.matches('.main:focus-visible')) tell('lead')
  })
  comeBack(list, () => shown.get(surface.data.current)?.line)
  followWidth()
  hearKeys(tell)
  hearHold(list, () => surface.data, tell)
  hearMenu(list, surface, (id) => known.get(id), tell)
  surface.onData((data) => {
    if (data.order.length < asked) asked = 0
    drawAll(data)
  })
  drawAll(surface.data)
  const { stand, current: aimed } = surface.data
  standAgain(list, stand, shown.get(stand?.id ?? '')?.line)
  keep(shown.get(aimed)?.line)
}
