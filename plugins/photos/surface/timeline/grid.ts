import { icon } from '@a-cloud/ui/surface'
import type { Chosen } from './chosen.ts'
import { lasting, type Dates } from './dates.ts'
import type { Held } from './held.ts'
import { daysBetween, GAP, layOut, rangeBetween, spotOf, step, type Day, type Layout } from './layout.ts'
import { glanceOf, type Pictures } from './pictures.ts'
import { endingOf, isVideo, keyOf, make, type Cell, type Words } from './types.ts'

const NOBODY = -1
const SHORT = 150

export type Anchor = { id: number; below: number }

export type Grid = {
  layout: () => Layout
  lay: (days: readonly number[], anchor?: Anchor) => void
  anchor: () => Anchor | undefined
  draw: () => void
  scrollTo: (top: number) => void
  focus: (index?: number) => void
}

export type GridWiring = {
  scroller: HTMLElement
  held: Held
  pictures: () => Pictures
  chosen: () => Chosen
  dates: () => Dates
  words: () => Words
  onSight: (sight: Range, near: Range) => void
  onOpen: (index: number) => void
  onDay: (day: Day) => void
}

export type Range = { from: number; to: number }

type Piece = { root: HTMLElement; shown: string }

const place = (element: HTMLElement, left: number, top: number, size?: number) => {
  element.style.transform = `translate(${left}px, ${top}px)`
  if (size !== undefined) element.style.width = element.style.height = `${size}px`
}

export function gridOf(wiring: GridWiring): Grid {
  const { scroller, held } = wiring
  const canvas = make('div', 'canvas')
  scroller.append(canvas)
  const room = () => canvas.clientWidth
  let layout = layOut([], room())
  let pairs: readonly number[] = []
  let current = 0
  let before = 0
  const cells = new Map<number, Piece>()
  const heads = new Map<number, HTMLElement>()

  const choose = (index: number, isRange: boolean) => {
    const cell = held.at(index)
    if (cell) wiring.chosen().toggle(index, cell, isRange)
  }

  const labelOf = (cell: Cell) => {
    const what = isVideo(cell) ? `${wiring.words().video}, ` : ''
    return `${what}${cell.name}, ${wiring.dates().moment(cell.taken)}`
  }

  const fill = (root: HTMLElement, index: number, cell: Cell | undefined) => {
    if (!cell) return root.replaceChildren()
    const address = wiring.pictures().address(cell)
    const open = make('button', 'open')
    open.type = 'button'
    open.setAttribute('aria-label', labelOf(cell))
    open.tabIndex = index === current ? 0 : NOBODY
    const glance = address === undefined ? glanceOf(cell) : undefined
    if (glance !== undefined) open.style.background = `center / cover url(${glance})`
    else if (address === undefined) open.append(make('span', 'sign', icon(isVideo(cell) ? 'play' : 'picture', { size: 24 }), endingOf(cell)))
    if (address !== undefined) {
      const picture = make('img', '')
      Object.assign(picture, { src: address, alt: '', draggable: false, decoding: 'async' })
      open.append(picture)
    }
    const marks = make('span', 'marks')
    if (isVideo(cell)) marks.append(icon('play', { size: 14, filled: true }), cell.seconds > 0 ? lasting(cell.seconds) : '')
    if (cell.favourite) marks.append(icon('star', { size: 14, filled: true }))
    if (marks.childNodes.length > 0) open.append(marks)
    const check = make('input', 'ac-checkbox check')
    Object.assign(check, { type: 'checkbox', checked: wiring.chosen().has(cell.id), tabIndex: NOBODY })
    check.setAttribute('aria-label', wiring.words().choose.replace('{name}', cell.name))
    root.classList.toggle('chosen', wiring.chosen().has(cell.id))
    root.replaceChildren(open, check)
  }

  const drawCell = (index: number) => {
    const cell = held.at(index)
    const found = cells.get(index)
    const piece = found ?? { root: make('div', 'cell'), shown: '?' }
    if (!found) {
      piece.root.dataset.index = String(index)
      const { left, top, size } = spotOf(layout, index)
      place(piece.root, left, top, size)
      canvas.append(piece.root)
      cells.set(index, piece)
    }
    const shown = cell ? [keyOf(cell), wiring.pictures().address(cell), cell.favourite, wiring.chosen().has(cell.id), index === current].join(' ') : ''
    if (shown === piece.shown) return
    const hadFocus = piece.root.contains(document.activeElement)
    fill(piece.root, index, cell)
    piece.shown = shown
    if (hadFocus) piece.root.querySelector<HTMLElement>('.open')?.focus({ preventScroll: true })
  }

  const drawHead = (day: Day) => {
    if (heads.has(day.day)) return
    const button = make('button', 'day', make('span', '', wiring.dates().day(day.day, layout.size < SHORT)))
    button.type = 'button'
    button.title = `${wiring.dates().day(day.day, false)}. ${wiring.words().chooseDay}`
    button.addEventListener('click', () => wiring.onDay(day))
    const width = Math.min(layout.columns - day.column, day.count) * (layout.size + GAP) - GAP
    place(button, day.column * (layout.size + GAP), day.top)
    button.style.maxWidth = `${layout.columns === day.column + day.count || day.count > layout.columns ? width : width - GAP}px`
    const root = make('h2', 'head', button)
    canvas.append(root)
    heads.set(day.day, root)
  }

  const draw = () => {
    const { scrollTop, clientHeight } = scroller
    const spare = clientHeight / 2
    const [top, bottom] = [scrollTop - spare, scrollTop + clientHeight + spare]
    const { from, to } = rangeBetween(layout, top, bottom)
    for (const [index, { root }] of cells) {
      if (index >= from && index < to) continue
      root.remove()
      cells.delete(index)
    }
    const days = daysBetween(layout, top, bottom)
    const shown = new Set(days.map(({ day }) => day))
    for (const [day, root] of heads) {
      if (shown.has(day)) continue
      root.remove()
      heads.delete(day)
    }
    days.forEach(drawHead)
    for (let index = from; index < to; index += 1) drawCell(index)
    const seen = rangeBetween(layout, scrollTop, scrollTop + clientHeight)
    const isDown = scrollTop >= before
    before = scrollTop
    wiring.onSight(seen, rangeBetween(layout, scrollTop - clientHeight * (isDown ? 0.5 : 3), scrollTop + clientHeight * (isDown ? 4 : 1.5)))
  }

  const anchor = (): Anchor | undefined => {
    if (scroller.scrollTop < 1) return undefined
    const { from, to } = rangeBetween(layout, scroller.scrollTop, scroller.scrollTop + scroller.clientHeight)
    for (let index = from; index < to; index += 1) {
      const cell = held.at(index)
      if (cell) return { id: cell.id, below: spotOf(layout, index).top - scroller.scrollTop }
    }
    return undefined
  }

  const lay = (days: readonly number[], kept?: Anchor) => {
    pairs = days
    layout = layOut(pairs, room())
    current = Math.min(current, Math.max(0, layout.total - 1))
    canvas.style.height = `${layout.height}px`
    for (const { root } of cells.values()) root.remove()
    for (const root of heads.values()) root.remove()
    cells.clear()
    heads.clear()
    const index = kept === undefined ? undefined : held.indexOf(kept.id)
    if (kept && index !== undefined) scroller.scrollTop = spotOf(layout, index).top - kept.below
    draw()
  }

  const focus = (index = current) => {
    current = index
    const { top, size } = spotOf(layout, index)
    if (top < scroller.scrollTop + 60) scroller.scrollTop = top - 60
    if (top + size > scroller.scrollTop + scroller.clientHeight) scroller.scrollTop = top + size - scroller.clientHeight + 8
    draw()
    cells.get(index)?.root.querySelector<HTMLElement>('.open')?.focus({ preventScroll: true })
  }

  const indexOf = (target: EventTarget | null) => {
    const root = target instanceof Element ? target.closest<HTMLElement>('.cell') : null
    return root ? Number(root.dataset.index) : undefined
  }

  canvas.addEventListener('click', (event) => {
    const index = indexOf(event.target)
    if (index === undefined) return
    current = index
    const isCheck = event.target instanceof HTMLInputElement
    if (isCheck || wiring.chosen().count() > 0) choose(index, event.shiftKey)
    else wiring.onOpen(index)
  })
  canvas.addEventListener('keydown', (event) => {
    const index = indexOf(event.target)
    if (index === undefined || event.ctrlKey || event.metaKey || event.altKey) return
    if (event.key === 'x' || event.key === ' ') choose(index, event.shiftKey)
    else {
      const next = step(layout, index, event.key)
      if (next === index) return
      focus(next)
    }
    event.preventDefault()
  })
  scroller.addEventListener('scroll', () => requestAnimationFrame(draw), { passive: true })
  new ResizeObserver(() => {
    if (Math.abs(layOut(pairs, room()).size - layout.size) < 0.01) return draw()
    lay(pairs, anchor())
  }).observe(scroller)

  return { layout: () => layout, lay, anchor, draw, focus, scrollTo: (top) => scroller.scrollTo({ top }) }
}
