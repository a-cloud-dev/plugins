import { isCut } from '../file/aside.ts'
import { Store } from '../core/store.ts'
import { adding, removing, setting, type Board } from '../model/board.ts'
import type { Changes } from '../model/change.ts'
import { contains, hits, united, type Point, type Rect } from '../model/geometry.ts'
import { grownBy, type Measure } from '../model/layout.ts'
import { above, below, shifted } from '../model/order.ts'
import { INK, freshId, holdsText, type Patch, type Thing } from '../model/thing.ts'
import { Undo } from '../model/undo.ts'
import type { Stage } from '../draw/stage.ts'
import { fitted, part, toBoard, zoomed, type View } from '../draw/view.ts'
import { START, type Look, type Tool } from './style.ts'

export type Shown = {
  readonly tool: Tool
  readonly isKept: boolean
  readonly chosen: ReadonlySet<string>
  readonly editing: string | null
  readonly looks: Readonly<Record<Tool, Look>>
  readonly view: View
  readonly writes: boolean
  readonly canUndo: boolean
  readonly canRedo: boolean
  readonly isMoving: boolean
  readonly turn: number
}

type Parts = { readonly board: Board; readonly stage: Stage; readonly measure: Measure; readonly me: string; readonly onChange: () => void }

const RESIZING: readonly string[] = ['text', 'size', 'fixed']
const FRAME_EDGE = 60
const SLACK = 6

export class Editor {
  readonly board: Board
  readonly stage: Stage
  readonly undoing: Undo
  readonly store: Store<Shown>
  readonly me: string
  takenBy: (id: string) => string | null = () => null
  onTaken: (name: string) => void = () => undefined
  finish: () => void = () => undefined
  onLong: () => void = () => undefined

  constructor(private parts: Parts) {
    this.board = parts.board
    this.stage = parts.stage
    this.me = parts.me
    this.undoing = new Undo(this.board, () => this.told())
    this.store = new Store<Shown>({ tool: 'select', isKept: false, chosen: new Set(), editing: null, looks: START, view: this.stage.view, writes: true, canUndo: false, canRedo: false, isMoving: false, turn: 0 })
    this.board.subscribe(() => this.lapse())
  }

  get state(): Shown {
    return this.store.get()
  }

  get chosen(): readonly Thing[] {
    return this.board.all().filter(({ id }) => this.state.chosen.has(id))
  }

  private told(): void {
    this.store.set({ canUndo: this.undoing.canUndo, canRedo: this.undoing.canRedo })
  }

  private lapse(): void {
    const { chosen, editing, turn } = this.state
    const there = [...chosen].filter((id) => this.board.get(id))
    this.store.set({ turn: turn + 1, ...(there.length < chosen.size ? { chosen: new Set(there) } : {}), ...(editing && !this.board.get(editing) ? { editing: null } : {}) })
    if (this.stage.editing !== this.state.editing) this.stage.editing = this.state.editing
  }

  use(tool: Tool, isKept = false): void {
    if (!this.state.writes && !['select', 'hand', 'comment'].includes(tool)) return
    this.edit(null)
    this.store.set({ tool, isKept, ...(tool === 'select' || tool === 'hand' ? {} : { chosen: new Set() }) })
    this.stage.soon()
  }

  used(): void {
    if (!this.state.isKept) this.store.set({ tool: 'select' })
  }

  choose(ids: Iterable<string>): void {
    this.store.set({ chosen: new Set(ids) })
    this.stage.soon()
  }

  edit(id: string | null): void {
    const thing = id === null ? undefined : this.board.get(id)
    const editing = thing && holdsText(thing) && !thing.locked && this.state.writes ? id : null
    if (editing === this.state.editing) return
    if (editing !== null && thing && isCut(thing)) return this.onLong()
    const taken = editing === null ? null : this.takenBy(editing)
    if (taken !== null) return this.onTaken(taken)
    const before = this.state.editing
    this.stage.editing = editing
    this.store.set({ editing, ...(editing ? { chosen: new Set([editing]) } : {}) })
    this.stage.spoil([before, editing].flatMap((one) => one ?? []))
    this.stage.soon()
  }

  run(changes: Changes, isAmending = false): void {
    if (!this.state.writes || changes.size === 0) return
    if (isAmending) this.undoing.amend(changes)
    else this.undoing.run(changes)
    this.parts.onChange()
  }

  patch(patches: Iterable<readonly [string, Patch]>, isAmending = false): void {
    const all = [...patches].flatMap(([id, patch]) => {
      const thing = this.board.get(id)
      return thing ? [[id, this.fitted(thing, patch)] as const] : []
    })
    this.run(setting(all), isAmending)
  }

  private fitted(thing: Thing, patch: Patch): Patch {
    const next = { ...thing, ...patch }
    const isWider = 'w' in patch && next.kind === 'text' && next.fixed
    if (!isWider && !Object.keys(patch).some((key) => RESIZING.includes(key))) return patch
    if (next.kind !== 'text' && next.kind !== 'shape') return patch
    const { w, h } = grownBy(next, this.parts.measure)
    const shift = next.kind === 'text' && !next.fixed ? { center: (next.w - w) / 2, right: next.w - w, left: 0 }[next.align] : 0
    return { ...patch, w, h, ...(shift === 0 ? {} : { x: next.x + shift }) }
  }

  style(look: Look): void {
    const { tool, looks, chosen } = this.state
    if (chosen.size === 0) return this.store.set({ looks: { ...looks, [tool]: { ...looks[tool], ...look } } })
    const things = this.chosen.filter(({ locked }) => !locked)
    this.patch(things.map((thing) => [thing.id, look]))
    const next = { ...looks }
    for (const { kind } of things) if (kind in next && kind !== 'other' && kind !== 'picture') next[kind] = { ...next[kind], ...look }
    this.store.set({ looks: next })
  }

  add(things: readonly Thing[], isChosen = true): readonly Thing[] {
    const back = things.filter(({ kind }) => kind === 'frame')
    const front = things.filter(({ kind }) => kind !== 'frame')
    const [low, high] = [below(this.board.all(), back.length), above(this.board.all(), front.length)]
    const placed = [...back.map((thing, at) => ({ ...thing, z: low[at] ?? thing.z })), ...front.map((thing, at) => ({ ...thing, z: high[at] ?? thing.z }))]
    this.run(adding(placed))
    if (isChosen) this.choose(placed.map(({ id }) => id))
    return placed
  }

  remove(ids: Iterable<string> = this.state.chosen): void {
    this.run(removing([...ids].filter((id) => this.board.get(id)?.locked === false)))
  }

  duplicate(things: readonly Thing[] = this.chosen, dx = 24, dy = 24): readonly Thing[] {
    return this.add(copies(this.withContents(things), dx, dy))
  }

  withContents(things: readonly Thing[]): readonly Thing[] {
    const frames = new Set(things.flatMap(({ kind, id }) => (kind === 'frame' ? [id] : [])))
    const ids = new Set(things.map(({ id }) => id))
    return frames.size === 0 ? things : [...things, ...this.board.all().filter(({ id, frame }) => frame !== null && frames.has(frame) && !ids.has(id))]
  }

  order(where: 'front' | 'back' | 'up' | 'down'): void {
    const things = this.chosen
    if (where === 'up' || where === 'down') return this.patch([...shifted(this.board.all(), this.state.chosen, where === 'up')].map(([id, z]) => [id, { z }]))
    const rest = this.board.all().filter(({ id }) => !this.state.chosen.has(id))
    const keys = where === 'front' ? above(rest, things.length) : below(rest, things.length)
    this.patch(things.map(({ id, z }, at) => [id, { z: keys[at] ?? z }]))
  }

  group(): void {
    const id = freshId(10)
    if (this.state.chosen.size > 1) this.patch(this.chosen.map((thing) => [thing.id, { groups: [...thing.groups, id] }]))
  }

  ungroup(): void {
    this.patch(this.chosen.filter(({ groups }) => groups.length > 0).map((thing) => [thing.id, { groups: thing.groups.slice(0, -1) }]))
  }

  lock(isLocked: boolean): void {
    this.patch(this.chosen.map(({ id }) => [id, { locked: isLocked }]))
  }

  undo(): void {
    this.back(this.undoing.undo())
  }

  redo(): void {
    this.back(this.undoing.redo())
  }

  private back(ids: readonly string[]): void {
    this.edit(null)
    this.choose(ids.filter((id) => this.board.get(id)))
    this.parts.onChange()
  }

  whole(id: string): readonly string[] {
    const group = this.board.get(id)?.groups.at(-1)
    return group ? this.board.all().flatMap((thing) => (thing.groups.at(-1) === group ? [thing.id] : [])) : [id]
  }

  at(point: Point, reach = SLACK): Thing | undefined {
    const slack = reach / this.state.view.zoom
    const there = this.stage.row().findLast((thing) => hits(thing, point, slack, this.stage.find))
    return there ?? this.stage.row().findLast((thing) => thing.kind === 'frame' && this.isTitle(thing, point))
  }

  within(point: Point): Thing | undefined {
    return this.stage.row().findLast((thing) => thing.kind === 'shape' && hits({ ...thing, fill: INK }, point, 0, this.stage.find))
  }

  private isTitle(frame: Thing, { x, y }: Point): boolean {
    const { zoom } = this.state.view
    return x >= frame.x && x <= frame.x + frame.w && y <= frame.y && y >= frame.y - 24 / zoom
  }

  frameAt(rect: Rect): string | null {
    const middle = { x: rect.x + rect.w / 2, y: rect.y + rect.h / 2, w: 0, h: 0 }
    return this.board.all().findLast((thing) => thing.kind === 'frame' && contains(thing, middle))?.id ?? null
  }

  rectOf(things: readonly Thing[]): Rect {
    return united(things.map((thing) => this.stage.bounds(thing)))
  }

  middle(): Point {
    const { w, h } = this.stage
    return toBoard({ x: w / 2, y: h / 2 }, this.state.view)
  }

  zoom(by: number, at: Point = { x: this.stage.w / 2, y: this.stage.h / 2 }): void {
    this.stage.look(zoomed(this.stage.view, this.stage.view.zoom * by, at))
  }

  show(things: readonly Thing[] = this.board.all(), most = 1): void {
    const { w, h } = this.stage
    if (things.length === 0) return this.stage.look({ x: -w / 2, y: -h / 2, zoom: 1 })
    this.stage.look(fitted(this.rectOf(things), w, h, Math.min(FRAME_EDGE, w / 12), most))
  }

  reveal(things: readonly Thing[]): void {
    const { w, h } = this.stage
    const rect = this.rectOf(things)
    if (contains(part(this.stage.view, w, h), rect)) return
    const { zoom } = this.stage.view
    if (rect.w * zoom > w || rect.h * zoom > h) return this.show(things)
    this.stage.look({ zoom, x: rect.x + rect.w / 2 - w / 2 / zoom, y: rect.y + rect.h / 2 - h / 2 / zoom })
  }
}

export function copies(things: readonly Thing[], dx: number, dy: number, nameOf: (nth: number) => string = () => freshId()): Thing[] {
  const ids = new Map(things.map(({ id }, nth) => [id, nameOf(nth)]))
  const groups = new Map(things.flatMap(({ groups: held }) => held).map((id) => [id, freshId(10)]))
  return things.map((thing) => ({
    ...thing,
    id: ids.get(thing.id) ?? freshId(),
    x: thing.x + dx,
    y: thing.y + dy,
    locked: false,
    groups: thing.groups.map((id) => groups.get(id) ?? id),
    frame: thing.frame === null ? null : (ids.get(thing.frame) ?? thing.frame),
    start: thing.start && { ...thing.start, id: ids.get(thing.start.id) ?? thing.start.id },
    end: thing.end && { ...thing.end, id: ids.get(thing.end.id) ?? thing.end.id },
    more: Object.fromEntries(Object.entries(thing.more).filter(([key]) => key !== 'label')),
  }))
}
