import { Drawings, themeOf } from './draw/objects.ts'
import { headsOf } from './draw/heads.ts'
import { frameOf, hitAt, shownX, shownY, type Hit, type Lens } from './draw/lens.ts'
import { drawScene, type Ringed, type Scene } from './draw/painter.ts'
import { keyOf } from './draw/prepared.ts'
import { areaOf } from './names.ts'
import type { SheetSession } from './session.ts'
import { FLAG, type Area, type Frame, type Thing, type Window } from './types.ts'

const AHEAD = [900, 700] as const
const NEAR = 160
const MARGIN = 6

type Parts = { area: HTMLElement; canvas: HTMLCanvasElement; scroller: HTMLElement; sizer: HTMLElement }

export type Shown = {
  zoom: number
  dark: boolean
  readOnly: boolean
  hidden: readonly [row: number, col: number] | null
  rings: readonly Ringed[]
  arrows: Scene['arrows']
  writing: number | null
}

export class Stage {
  readonly drawings: Drawings
  dragging = false
  moved: Scene['moved'] = null
  guide: { x: number | null; y: number | null; text: string } | null = null
  private parts: Parts | null = null
  private shown: Shown = { zoom: 1, dark: false, readOnly: false, hidden: null, rings: [], arrows: [], writing: null }
  private extra: readonly Ringed[] = []
  private waiting = false
  private shifted = false
  private grown: readonly [number, number] = [0, 0]
  private places = new Map<number, readonly [number, number]>()
  private sheet = 0
  private paper = false
  private listeners = new Set<() => void>()

  constructor(readonly session: SheetSession) {
    this.drawings = new Drawings(session.engine, () => {
      this.shifted = true
      this.paint()
    })
  }

  attach(parts: Parts): () => void {
    this.parts = parts
    const { scroller } = parts
    const scrolled = () => this.scrolled()
    const watch = new ResizeObserver(() => this.scrolled())
    scroller.addEventListener('scroll', scrolled, { passive: true })
    watch.observe(parts.area)
    const free = this.session.store.subscribe(() => this.changed())
    this.scrolled()
    return () => {
      free()
      watch.disconnect()
      scroller.removeEventListener('scroll', scrolled)
      this.parts = null
    }
  }

  onMove(listener: () => void): () => void {
    this.listeners.add(listener)
    return () => void this.listeners.delete(listener)
  }

  set(shown: Shown): void {
    const zoomed = shown.zoom !== this.shown.zoom
    const held = this.scroll
    this.shown = shown
    if (zoomed && this.parts) {
      this.grow(held)
      this.parts.scroller.scrollTo(held[0] * shown.zoom, held[1] * shown.zoom)
      this.scrolled()
    }
    this.paint()
  }

  ring(rings: readonly Ringed[]): void {
    this.extra = rings
    this.paint()
  }

  get zoom(): number {
    return this.shown.zoom
  }

  get scroll(): readonly [x: number, y: number] {
    const { scroller } = this.parts ?? {}
    return scroller ? [scroller.scrollLeft / this.shown.zoom, scroller.scrollTop / this.shown.zoom] : [0, 0]
  }

  lens(): Lens | null {
    const { window } = this.session.store.get()
    if (!window || !this.parts) return null
    const { scroller } = this.parts
    const digits = String((window.rows.at(-1)?.[0] ?? 0) + 1).length
    return { window, zoom: this.shown.zoom, scroll: this.scroll, size: [scroller.clientWidth, scroller.clientHeight], heads: headsOf(window, digits, window.headings) }
  }

  spot(event: { clientX: number; clientY: number }): readonly [left: number, top: number] {
    const frame = this.parts?.area.getBoundingClientRect()
    return [event.clientX - (frame?.left ?? 0), event.clientY - (frame?.top ?? 0)]
  }

  hit(event: { clientX: number; clientY: number }): Hit | null {
    const lens = this.lens()
    return lens && hitAt(lens, ...this.spot(event))
  }

  framed([x, y, width, height]: Frame): { left: number; top: number; width: number; height: number } | null {
    const lens = this.lens()
    if (!lens) return null
    const left = Math.round(shownX(lens, x))
    const top = Math.round(shownY(lens, y))
    return { left, top, width: Math.round(shownX(lens, x) + width * lens.zoom) - left, height: Math.round(shownY(lens, y) + height * lens.zoom) - top }
  }

  areaFrame(area: Area): Frame | null {
    const { window } = this.session.store.get()
    return window && frameOf(window, area)
  }

  cellFrame(row: number, col: number): Frame | null {
    return this.areaFrame([row, col, row, col])
  }

  filtered([row, col]: readonly [number, number]): boolean {
    const { window } = this.session.store.get()
    return window?.cells.some((cell) => cell[0] === row && cell[1] === col && (cell[4] & FLAG.filter) !== 0) ?? false
  }

  fitting(): number {
    const { view } = this.session.store.get()
    const lens = this.lens()
    const frame = view.ranges[0] && this.areaFrame(view.ranges[0])
    if (!frame || !lens) return 1
    return Math.min((lens.size[0] - lens.heads[0] - 8) / frame[2], (lens.size[1] - lens.heads[1] - 8) / frame[3])
  }

  ringsAt(cells: readonly string[]): readonly Ringed[] {
    return cells.flatMap((cell) => {
      const area = areaOf(cell.split('!').at(-1) ?? '')
      return area ? [{ area, colour: '#d33333', width: 2 }] : []
    })
  }

  reveal([x, y, width, height]: Frame): void {
    const lens = this.lens()
    if (!lens || !this.parts) return
    const { scroller } = this.parts
    const { window, zoom, size, heads } = lens
    const [left, top] = this.scroll
    const across = (size[0] - heads[0]) / zoom
    const down = (size[1] - heads[1]) / zoom
    const to = (from: number, at: number, length: number, still: number, room: number) => {
      if (at < still) return from
      if (at - from < still || length > room - still) return at - still
      return at + length - from > room - MARGIN ? at + length - room + MARGIN : from
    }
    const next = [to(left, x, width, window.frozen[1], across), to(top, y, height, window.frozen[0], down)] as const
    if (Math.abs(next[0] - left) < 0.5 && Math.abs(next[1] - top) < 0.5) return
    this.grow(next)
    scroller.scrollTo(next[0] * zoom, next[1] * zoom)
    this.scrolled()
  }

  nudge(dx: number, dy: number): void {
    const { scroller } = this.parts ?? {}
    if (!scroller) return
    const [x, y] = this.scroll
    this.grow([x + dx, y + dy])
    scroller.scrollBy(dx, dy)
  }

  rows(): number {
    const lens = this.lens()
    if (!lens) return 20
    const from = lens.scroll[1] + lens.window.frozen[0]
    const to = from + (lens.size[1] - lens.heads[1]) / lens.zoom - lens.window.frozen[0]
    return Math.max(1, lens.window.rows.filter(([, start, size]) => start >= from && start + size <= to).length - 1)
  }

  paint(): void {
    if (this.waiting) return
    this.waiting = true
    requestAnimationFrame(() => {
      this.waiting = false
      const { shifted } = this
      this.shifted = false
      if (shifted) for (const listener of this.listeners) listener()
      this.draw()
    })
  }

  private changed(): void {
    const { view, window } = this.session.store.get()
    if (view.sheet !== this.sheet && this.parts) {
      this.places.set(this.sheet, this.scroll)
      this.sheet = view.sheet
      const [x, y] = this.places.get(view.sheet) ?? [0, 0]
      this.grown = [0, 0]
      this.grow([x, y])
      this.parts.scroller.scrollTo(x * this.zoom, y * this.zoom)
      this.scrolled()
    }
    if (Boolean(window?.paper) !== this.paper && this.parts) this.turned(view.cell.frame)
    this.grow(this.scroll)
    this.paint()
  }

  private turned(cell: Frame): void {
    this.paper = !this.paper
    this.grown = [0, 0]
    this.grow([0, 0])
    this.parts?.scroller.scrollTo(0, 0)
    this.scrolled()
    this.reveal(cell)
  }

  private grow([x, y]: readonly [number, number]): void {
    const window = this.session.store.get().window
    if (!this.parts || !window) return
    const { sizer, scroller } = this.parts
    const { zoom } = this
    if (window.paper) {
      const [left, top] = this.lens()?.heads ?? [0, 0]
      sizer.style.width = `${window.paper.end[1] * zoom + left}px`
      sizer.style.height = `${window.paper.end[0] * zoom + top}px`
      return
    }
    const wide = Math.max(window.end[1] * zoom, x * zoom) + scroller.clientWidth * 1.5
    const high = Math.max(window.end[0] * zoom, y * zoom) + scroller.clientHeight * 1.5
    const next = [Math.max(wide, this.grown[0]), Math.max(high, this.grown[1])] as const
    if (next[0] === this.grown[0] && next[1] === this.grown[1]) return
    this.grown = next
    sizer.style.width = `${next[0]}px`
    sizer.style.height = `${next[1]}px`
  }

  private scrolled(): void {
    const lens = this.lens()
    if (!lens || !this.parts) return
    const { window, zoom, scroll, size } = lens
    const [x, y, width, height] = window.place
    const [wide, high] = [size[0] / zoom, size[1] / zoom]
    const inside = (at: number, long: number, from: number, all: number) => at - NEAR >= from - (from === 0 ? NEAR : 0) && at + long + NEAR <= from + all
    if (!inside(scroll[0], wide, x, width) || !inside(scroll[1], high, y, height)) this.session.look([Math.max(0, scroll[0] - AHEAD[0]), Math.max(0, scroll[1] - AHEAD[1]), wide + 2 * AHEAD[0], high + 2 * AHEAD[1]])
    this.shifted = true
    this.paint()
  }

  private fit(canvas: HTMLCanvasElement, area: HTMLElement): readonly [number, number] {
    const [width, height] = [area.clientWidth, area.clientHeight]
    const [wide, high] = [Math.round(width * devicePixelRatio), Math.round(height * devicePixelRatio)]
    if (canvas.width !== wide || canvas.height !== high) {
      canvas.width = wide
      canvas.height = high
      canvas.style.width = `${width}px`
      canvas.style.height = `${height}px`
    }
    return [width, height]
  }

  private draw(): void {
    const lens = this.lens()
    const pen = this.parts?.canvas.getContext('2d')
    if (!lens || !pen || !this.parts) return
    const size = this.fit(this.parts.canvas, this.parts.area)
    const { view, chosen } = this.session.store.get()
    const { dark, hidden, rings, arrows, readOnly, writing } = this.shown
    const theme = themeOf(dark)
    pen.setTransform(devicePixelRatio, 0, 0, devicePixelRatio, 0, 0)
    const areas: readonly Area[] = chosen ? [] : view.ranges
    drawScene(pen, { lens: { ...lens, size }, theme, areas, active: view.cell.frame, rings: [...rings, ...this.extra], arrows, handle: !readOnly && !hidden, hidden: hidden && keyOf(...hidden), drawings: this.drawings, revision: view.revision, moved: this.moved, writing })
    if (!this.guide) return
    pen.fillStyle = theme.tint
    if (this.guide.x !== null) pen.fillRect(Math.round(this.guide.x), 0, 1, size[1])
    if (this.guide.y !== null) pen.fillRect(0, Math.round(this.guide.y), size[0], 1)
    pen.font = '12px Inter, system-ui, sans-serif'
    pen.fillText(this.guide.text, (this.guide.x ?? lens.heads[0]) + 6, (this.guide.y ?? lens.heads[1]) + 16)
  }
}

export function thingAt(window: Window, x: number, y: number): Thing | null {
  return window.objects.findLast(({ frame: [left, top, width, height] }) => x >= left - 4 && x <= left + width + 4 && y >= top - 4 && y <= top + height + 4) ?? null
}
