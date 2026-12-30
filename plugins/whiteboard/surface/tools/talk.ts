import { Store } from '../core/store.ts'
import type { Area } from '../file/desk.ts'
import { isRecord, numberOf } from '../model/check.ts'
import type { Point } from '../model/geometry.ts'
import type { Thing } from '../model/thing.ts'
import type { Editor } from './editor.ts'

export type Spot = { readonly x: number; readonly y: number; readonly thing: string | null; readonly across: number; readonly down: number }
export type Pin = Spot & { readonly id: number; readonly author: string | null; readonly count: number }
export type Pins = { readonly pins: readonly Pin[]; readonly thread: number | null; readonly spot: Spot | null }

const MOST = 1000
const share = (value: number): number => Math.max(0, Math.min(1, value))

const spotOf = (raw: Record<string, unknown>): Spot => ({ x: numberOf(raw.x), y: numberOf(raw.y), thing: typeof raw.thing === 'string' ? raw.thing : null, across: numberOf(raw.across), down: numberOf(raw.down) })
const pinOf = (raw: unknown): Pin[] => (isRecord(raw) ? [{ ...spotOf(raw), id: numberOf(raw.id), author: typeof raw.author === 'string' ? raw.author : null, count: numberOf(raw.count) }] : [])

export function pinsOf(data: unknown): Pins {
  if (!isRecord(data)) return { pins: [], thread: null, spot: null }
  const pins = Array.isArray(data.pins) ? data.pins.slice(0, MOST).flatMap(pinOf) : []
  return { pins, thread: typeof data.thread === 'number' ? data.thread : null, spot: isRecord(data.spot) ? spotOf(data.spot) : null }
}

export class Talk {
  readonly store = new Store<Pins>({ pins: [], thread: null, spot: null })
  private wanted: number | null = null

  constructor(private area: Area, private editor: Editor) {
    area.onMessage(({ type, data }) => {
      if (type === 'pins') this.store.set(pinsOf(data))
      if (type === 'goto' && typeof data === 'number') this.wanted = data
      if (type === 'pins' || type === 'goto') this.go()
    })
  }

  at(spot: Spot): Point {
    const thing = spot.thing === null ? undefined : this.editor.stage.find(spot.thing)
    if (!thing) return { x: spot.x, y: spot.y }
    const { x, y, w, h } = this.editor.stage.bounds(thing)
    return { x: x + w * spot.across, y: y + h * spot.down }
  }

  begin(point: Point, thing: Thing | undefined = this.editor.at(point) ?? this.editor.within(point)): void {
    const rect = thing && this.editor.stage.bounds(thing)
    const spot: Spot = { ...point, thing: thing?.id ?? null, across: rect ? share((point.x - rect.x) / (rect.w || 1)) : 0, down: rect ? share((point.y - rect.y) / (rect.h || 1)) : 0 }
    this.store.set({ spot, thread: null })
    this.area.send('comment', spot)
  }

  beside(things: readonly Thing[]): void {
    const { x, y, w } = this.editor.rectOf(things)
    this.begin({ x: x + w, y }, things[0])
  }

  open(id: number): void {
    this.store.set({ thread: id, spot: null })
    this.area.send('thread', id)
  }

  private go(): void {
    const pin = this.store.get().pins.find(({ id }) => id === this.wanted)
    if (!pin) return
    this.wanted = null
    const { x, y } = this.at(pin)
    const { stage } = this.editor
    const zoom = Math.max(0.6, stage.view.zoom)
    stage.look({ zoom, x: x - stage.w / 2 / zoom, y: y - stage.h / 2 / zoom })
  }
}
