import './list.css'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { hearHold } from './list/hold.ts'
import { hearMenu } from './list/menu.ts'
import { isKey } from './list/parts.ts'
import { drawRow, heading } from './list/row.ts'
import { swipes } from './list/swipe.ts'
import type { ListData, Tell } from './list/types.ts'

const NARROW = 620
const NEAR_END = 600

function keep(row: HTMLElement | undefined): void {
  row?.scrollIntoView({ block: 'nearest' })
}

type Shown = Map<string, { print: string; line: HTMLLIElement }>

const print = (data: ListData, at: number): string => {
  const row = data.rows[at]
  if (!row) return ''
  return JSON.stringify([row, data.chosen.includes(row.id), data.current === row.id, data.open === row.id, data.previews, data.marked, data.acts, data.swipe, data.words.star])
}

function linesOf(data: ListData, drawn: Shown): HTMLElement[] {
  const lines: HTMLElement[] = []
  let section = ''
  for (const row of data.rows) {
    const held = drawn.get(row.id)
    if (!held) continue
    if (row.section !== section) lines.push(heading(row.section, data))
    section = row.section
    lines.push(held.line)
  }
  if (!data.more) return lines
  const end = document.createElement('li')
  end.className = 'end'
  end.textContent = data.words.loading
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

function followWidth(): void {
  const size = () => document.documentElement.classList.toggle('narrow', innerWidth < NARROW)
  addEventListener('resize', size)
  size()
}

function drawRows(data: ListData, shown: Shown, tell: Tell): Shown {
  const next: Shown = new Map()
  data.rows.forEach((row, at) => {
    const known = shown.get(row.id)
    const wanted = print(data, at)
    if (known?.print === wanted) return next.set(row.id, known)
    const line = drawRow(row, data, tell)
    if (data.swipe) swipes(line, () => tell('act', { id: row.id, act: data.swipe }))
    known?.line.replaceWith(line)
    return next.set(row.id, { print: wanted, line })
  })
  return next
}

export default function draw(surface: SurfaceArea<ListData>): void {
  const list = document.createElement('ul')
  list.className = 'list'
  list.setAttribute('role', 'list')
  document.body.append(list)
  let shown: Shown = new Map()
  let asked = 0
  let current = ''
  const tell: Tell = (type, data = '') => surface.send(type, data)

  const drawAll = (data: ListData) => {
    const focused = document.activeElement !== document.body
    const next = drawRows(data, shown, tell)
    list.dataset.density = data.density
    const lines = linesOf(data, next)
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
    const { rows, more } = surface.data
    if (!more || asked === rows.length) return
    if (list.scrollHeight - list.scrollTop - list.clientHeight > NEAR_END) return
    asked = rows.length
    tell('more')
  }

  list.addEventListener('scroll', look, { passive: true })
  followWidth()
  hearKeys(tell)
  hearHold(list, () => surface.data, tell)
  hearMenu(list, () => surface.data, tell)
  surface.onData((data) => {
    if (data.rows.length < asked) asked = 0
    drawAll(data)
  })
  drawAll(surface.data)
}
