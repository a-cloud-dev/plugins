import type { Board } from '../model/board.ts'
import { bounds, grown, meets, united, type Rect } from '../model/geometry.ts'
import type { Measure } from '../model/layout.ts'
import type { Thing } from '../model/thing.ts'
import { paper } from './colour.ts'
import { paint, type Scene, type Shown } from './paint.ts'
import { part, type View } from './view.ts'

type Parts = { readonly host: HTMLElement; readonly board: Board; readonly measure: Measure; readonly picture: (key: string) => Shown | null; readonly label: (thing: Thing) => string }
type Pen = CanvasRenderingContext2D
export type Over = (pen: Pen, view: View) => void

const CHEAP_MS = 7
const STILL_MS = 110
const SHARE = 4
const SHADE = 14

function canvas(host: HTMLElement | null): { element: HTMLCanvasElement; pen: Pen } {
  const element = document.createElement('canvas')
  const pen = element.getContext('2d')
  if (!pen) throw new Error('nothing to draw on')
  element.setAttribute('aria-hidden', 'true')
  host?.append(element)
  return { element, pen }
}

export class Stage {
  view: View = { x: 0, y: 0, zoom: 1 }
  dark = false
  editing: string | null = null
  over: Over = () => undefined
  onView: (view: View) => void = () => undefined
  w = 0
  h = 0
  private lifted: ReadonlyMap<string, Thing> = new Map()
  private hidden = new Set<string>()
  private base
  private top
  private sheet = canvas(null)
  private drawn: View = { x: 0, y: 0, zoom: 1 }
  private stale: Rect[] | 'all' = 'all'
  private wanted = 0
  private cost = 0
  private last = 0
  private still: ReturnType<typeof setTimeout> | null = null
  private ratio = 1
  private rects = new WeakMap<Thing, { rect: Rect; from: Thing | undefined; to: Thing | undefined }>()
  private rows: { of: readonly Thing[]; row: readonly Thing[] } = { of: [], row: [] }
  private places = new Map<string, Rect>()

  constructor(private parts: Parts) {
    this.base = canvas(parts.host)
    this.top = canvas(parts.host)
    parts.board.subscribe(({ ids }) => this.changed(ids))
  }

  find = (id: string): Thing | undefined => this.lifted.get(id) ?? this.parts.board.get(id)

  bounds(thing: Thing): Rect {
    const [from, to] = [thing.start && this.find(thing.start.id), thing.end && this.find(thing.end.id)].map((one) => one ?? undefined)
    const known = this.rects.get(thing)
    if (known && known.from === from && known.to === to) return known.rect
    const rect = bounds(thing, this.find)
    this.rects.set(thing, { rect, from, to })
    return rect
  }

  size(w: number, h: number, ratio: number): void {
    if (w === this.w && h === this.h && ratio === this.ratio) return
    Object.assign(this, { w, h })
    this.ratio = ratio
    for (const { element } of [this.base, this.top, this.sheet]) {
      element.width = Math.round(w * ratio)
      element.height = Math.round(h * ratio)
      element.style.width = `${w}px`
      element.style.height = `${h}px`
    }
    this.again()
  }

  look(view: View): void {
    const step = view.zoom * this.ratio
    this.view = { zoom: view.zoom, x: Math.round(view.x * step) / step, y: Math.round(view.y * step) / step }
    this.onView(this.view)
    this.soon()
  }

  lift(things: ReadonlyMap<string, Thing>): void {
    const before = this.hidden
    this.lifted = things
    this.hidden = new Set(things.keys())
    if (things.size > 0) for (const { id, start, end } of this.parts.board.all()) if ((start && things.has(start.id)) || (end && things.has(end.id))) this.hidden.add(id)
    const now = this.hidden
    const turned = [...[...before].filter((id) => !now.has(id)), ...[...now].filter((id) => !before.has(id))]
    if (turned.length > 300) this.stale = 'all'
    else this.spoil(turned)
    this.soon()
  }

  again(): void {
    this.stale = 'all'
    this.soon()
  }

  soon(): void {
    this.wanted ||= requestAnimationFrame(() => {
      this.wanted = 0
      this.frame()
    })
  }

  spoil(ids: readonly string[]): void {
    if (this.stale === 'all') return
    for (const id of ids) {
      const before = this.places.get(id)
      if (before) this.stale.push(before)
      const thing = this.parts.board.get(id)
      if (thing) this.stale.push(grown(this.bounds(thing), SHADE))
    }
    if (this.stale.length > 200) this.stale = [united(this.stale)]
  }

  row(): readonly Thing[] {
    const all = this.parts.board.all()
    if (this.rows.of !== all) this.rows = { of: all, row: [...all.filter(({ kind }) => kind === 'frame'), ...all.filter(({ kind }) => kind !== 'frame')] }
    return this.rows.row
  }

  private changed(ids: ReadonlySet<string> | null): void {
    if (ids === null || ids.size > 300) this.again()
    else {
      const tied = this.parts.board.all().filter(({ start, end }) => (start && ids.has(start.id)) || (end && ids.has(end.id)))
      this.spoil([...ids, ...tied.map(({ id }) => id)])
    }
    this.soon()
  }

  scene(zoom: number): Scene {
    const { measure, picture, label } = this.parts
    return { dark: this.dark, zoom, find: this.find, measure, picture, editing: this.editing, label }
  }

  private fill(pen: Pen, region: Rect): void {
    const scene = this.scene(this.drawn.zoom)
    const { meta } = this.parts.board
    pen.fillStyle = paper(typeof meta.paper === 'string' ? meta.paper : '#ffffff', this.dark)
    pen.fillRect(region.x, region.y, region.w, region.h)
    for (const thing of this.row()) {
      if (this.hidden.has(thing.id)) continue
      const rect = this.bounds(thing)
      const title = thing.kind === 'frame' ? 26 / this.drawn.zoom : SHADE
      if (!meets(grown(rect, title), region)) continue
      this.places.set(thing.id, grown(rect, title))
      paint(pen, thing, scene)
    }
  }

  private region(rect: Rect): void {
    const { pen } = this.sheet
    const step = this.drawn.zoom * this.ratio
    const left = Math.floor((rect.x - this.drawn.x) * step) - 1
    const top = Math.floor((rect.y - this.drawn.y) * step) - 1
    const [wide, high] = [Math.ceil(rect.w * step) + 3, Math.ceil(rect.h * step) + 3]
    pen.save()
    pen.setTransform(1, 0, 0, 1, 0, 0)
    pen.beginPath()
    pen.rect(left, top, wide, high)
    pen.clip()
    pen.setTransform(step, 0, 0, step, -this.drawn.x * step, -this.drawn.y * step)
    this.fill(pen, { x: this.drawn.x + left / step, y: this.drawn.y + top / step, w: wide / step, h: high / step })
    pen.restore()
  }

  private whole(): void {
    const start = performance.now()
    this.drawn = this.view
    this.stale = []
    this.places.clear()
    this.region(part(this.view, this.w, this.h))
    this.last = performance.now()
    this.cost = this.last - start
  }

  private shift(): void {
    const step = this.view.zoom * this.ratio
    const { element, pen } = this.sheet
    const [dx, dy] = [Math.round((this.drawn.x - this.view.x) * step), Math.round((this.drawn.y - this.view.y) * step)]
    if (Math.abs(dx) > element.width * 0.8 || Math.abs(dy) > element.height * 0.8) return this.whole()
    pen.setTransform(1, 0, 0, 1, 0, 0)
    pen.globalCompositeOperation = 'copy'
    pen.drawImage(element, dx, dy)
    pen.globalCompositeOperation = 'source-over'
    this.drawn = this.view
    const all = part(this.view, this.w, this.h)
    const [wide, high] = [Math.abs(dx) / step, Math.abs(dy) / step]
    if (dx !== 0) this.region({ ...all, x: dx > 0 ? all.x : all.x + all.w - wide, w: wide })
    if (dy !== 0) this.region({ ...all, y: dy > 0 ? all.y : all.y + all.h - high, h: high })
  }

  private refresh(): void {
    const { view, drawn } = this
    const isZooming = view.zoom !== drawn.zoom
    if (this.stale !== 'all' && isZooming && this.cost > CHEAP_MS && performance.now() - this.last < Math.max(STILL_MS, this.cost * SHARE)) return this.later()
    if (this.stale === 'all' || isZooming) return this.whole()
    if (view.x !== drawn.x || view.y !== drawn.y) this.shift()
    const seen = part(view, this.w, this.h)
    const stale = this.stale.filter((rect) => meets(rect, seen))
    this.stale = []
    if (stale.length === 0) return
    const one = united(stale)
    if (stale.length > 12 || one.w * one.h > (seen.w * seen.h) / 2) this.region(one)
    else for (const rect of stale) this.region(rect)
  }

  private later(): void {
    if (this.still) clearTimeout(this.still)
    this.still = setTimeout(() => {
      this.last = 0
      this.soon()
    }, STILL_MS)
  }

  private frame(): void {
    if (this.w === 0) return
    this.refresh()
    const { pen, element } = this.base
    const { view, drawn, ratio } = this
    const scale = view.zoom / drawn.zoom
    pen.setTransform(1, 0, 0, 1, 0, 0)
    if (scale !== 1) {
      pen.fillStyle = paper(typeof this.parts.board.meta.paper === 'string' ? this.parts.board.meta.paper : '#ffffff', this.dark)
      pen.fillRect(0, 0, element.width, element.height)
    }
    pen.drawImage(this.sheet.element, (drawn.x - view.x) * view.zoom * ratio, (drawn.y - view.y) * view.zoom * ratio, element.width * scale, element.height * scale)
    this.above()
  }

  private above(): void {
    const { pen, element } = this.top
    const step = this.view.zoom * this.ratio
    pen.setTransform(1, 0, 0, 1, 0, 0)
    pen.clearRect(0, 0, element.width, element.height)
    pen.setTransform(step, 0, 0, step, -this.view.x * step, -this.view.y * step)
    const scene = this.scene(this.view.zoom)
    const seen = part(this.view, this.w, this.h)
    if (this.hidden.size > 0) {
      for (const thing of this.row()) {
        const now = this.hidden.has(thing.id) ? (this.lifted.get(thing.id) ?? thing) : null
        if (now && meets(this.bounds(now), seen)) paint(pen, now, scene)
      }
      for (const [id, thing] of this.lifted) if (!this.parts.board.get(id)) paint(pen, thing, scene)
    }
    pen.setTransform(this.ratio, 0, 0, this.ratio, 0, 0)
    this.over(pen, this.view)
  }
}
