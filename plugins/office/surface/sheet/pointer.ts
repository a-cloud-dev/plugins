import type { PointerEvent } from 'react'
import { coalesced } from '../core/coalesced.ts'
import type { Params } from '../core/session.ts'
import type { Hit } from './draw/lens.ts'
import { tileFrames } from './draw/objects.ts'
import { breaking, filling, fillDown, growing, linesOf, moving, resizing, type Drag } from './drags.ts'
import type { Editing } from './editing.ts'
import { areaName, cellName, holds, LAST_COL, LAST_ROW, spanned } from './names.ts'
import type { SheetSession } from './session.ts'
import type { Stage } from './stage.ts'
import type { Area, Table, Thing, View } from './types.ts'
import { cursorOf, zoneAt, type Zone } from './zones.ts'

type Touch = { x: number; y: number; at: number }

export type Asked = {
  filter: (col: number, row: number) => void
  replace: (to: string) => void
  edit: (thing: Thing) => void
  link: (link: string) => void
  rim: () => void
}

const EDGE = 26

export class Pointer {
  private drag: Drag | null = null
  private pressed = false
  private last: { event: PointerEvent; timer: ReturnType<typeof setInterval> | null } | null = null
  private touch: Touch | null = null
  private select: (params: Params) => Promise<void>

  constructor(
    readonly stage: Stage,
    readonly session: SheetSession,
    private editing: Editing,
    private asked: Asked,
    private readOnly: boolean,
  ) {
    const select = coalesced((params: Params) => session.run('selection.set', params))
    this.select = (params) => {
      const done = select(params)
      editing.hold(done)
      return done
    }
  }

  private get view(): View {
    return this.session.store.get().view
  }

  private zone(event: { clientX: number; clientY: number }): Zone | null {
    const lens = this.stage.lens()
    return lens && zoneAt(lens, this.view, ...this.stage.spot(event), this.readOnly)
  }

  down = (event: PointerEvent): void => {
    if (event.button !== 0) return
    if (event.pointerType !== 'mouse') {
      this.touch = { x: event.clientX, y: event.clientY, at: event.timeStamp }
      return
    }
    event.preventDefault()
    event.currentTarget.setPointerCapture(event.pointerId)
    this.pressed = true
    const started = this.start(event)
    this.editing.hold(started)
    void started.then(() => this.pressed || this.release(event))
  }

  move = (event: PointerEvent): void => {
    if (!this.drag) {
      if (event.pointerType === 'mouse' && event.buttons === 0) this.hover(event)
      return
    }
    const hit = this.stage.hit(event)
    if (hit) this.drag.move(hit, event)
    this.follow(event)
  }

  up = (event: PointerEvent): void => {
    const { touch } = this
    this.touch = null
    if (touch && Math.hypot(event.clientX - touch.x, event.clientY - touch.y) < 8 && event.timeStamp - touch.at < 500) return void this.tap(event)
    this.pressed = false
    this.release(event)
  }

  private release(event: PointerEvent): void {
    this.rest()
    const { drag } = this
    this.drag = null
    drag?.up(event)
    this.stage.dragging = false
  }

  grow(table: Table): void {
    this.stage.dragging = true
    this.drag = growing(this, table)
  }

  cancel = (): void => {
    this.touch = null
    this.drag = null
    this.rest()
    this.stage.dragging = false
    this.stage.guide = null
    this.stage.ring([])
  }

  double = (event: { clientX: number; clientY: number }): void => {
    const zone = this.zone(event)
    if (!zone || this.readOnly) return
    if (zone.kind === 'edge') return void this.session.run(zone.rows ? 'home.autofitRowHeight' : 'home.autofitColumnWidth', linesOf(zone, this.view.ranges))
    if (zone.kind === 'handle') return void fillDown(this)
    if (zone.kind === 'thing') return this.asked.edit(zone.thing)
    if (zone.kind === 'cell' || zone.kind === 'border') this.editing.begin(null, 'edit')
  }

  private async tap(event: PointerEvent): Promise<void> {
    const zone = this.zone(event)
    if (!zone) return
    const again = zone.kind !== 'thing' && !zone.hit.head && this.view.active[0] === zone.hit.row && this.view.active[1] === zone.hit.col && this.view.ranges.length === 1
    const started = this.start(event)
    this.editing.hold(started)
    await started
    this.release(event)
    if (again && !this.readOnly) this.editing.begin(null, 'edit')
  }

  private hover(event: PointerEvent): void {
    const zone = this.zone(event)
    if (zone) (event.currentTarget as HTMLElement).style.cursor = cursorOf(zone)
  }

  private follow(event: PointerEvent): void {
    const lens = this.stage.lens()
    if (!lens) return
    this.rest()
    const [left, top] = this.stage.spot(event)
    const over = (at: number, from: number, to: number) => (at < from ? at - from : at > to - EDGE ? at - to + EDGE : 0)
    const [dx, dy] = [over(left, lens.heads[0], lens.size[0]), over(top, lens.heads[1], lens.size[1])]
    if (!dx && !dy) return
    const timer = setInterval(() => {
      this.stage.nudge(dx, dy)
      const hit = this.stage.hit(event)
      if (hit) this.drag?.move(hit, event)
    }, 40)
    this.last = { event, timer }
  }

  private rest(): void {
    if (this.last?.timer) clearInterval(this.last.timer)
    this.last = null
  }

  private async start(event: PointerEvent): Promise<void> {
    const zone = this.zone(event)
    if (!zone) return
    const { hit } = zone
    if (zone.kind === 'rim' || zone.kind === 'margin' || zone.kind === 'desk') return this.beside(zone.kind === 'rim')
    this.stage.dragging = true
    if (this.editing.pointing && (zone.kind === 'cell' || zone.kind === 'head' || zone.kind === 'border' || zone.kind === 'handle')) {
      this.drag = this.pointing(hit, event.shiftKey)
      return
    }
    if (this.editing.now && !(await this.editing.commit('stay'))) return
    this.session.choose(null)
    if (zone.kind === 'knob') return void this.fold(zone.knob.group[4], zone.knob.rows, zone.knob.group[1], zone.knob.group[2])
    if (zone.kind === 'level') return void this.session.run('data.showLevels', zone.rows ? { rows: zone.level } : { cols: zone.level })
    if (zone.kind === 'thing') return this.session.settled().then(() => this.thing(this.zone(event), event))
    if (zone.kind === 'edge') this.drag = resizing(this, zone)
    else if (zone.kind === 'break') this.drag = breaking(this, zone.held)
    else if (zone.kind === 'handle') this.drag = filling(this)
    else if (zone.kind === 'border') this.drag = moving(this, hit, this.asked.replace)
    else if (zone.kind === 'filter') {
      await this.select({ range: cellName(hit.row, hit.col) })
      this.asked.filter(hit.col, hit.row)
    } else if (zone.kind === 'box') {
      await this.select({ range: cellName(hit.row, hit.col) })
      void this.session.run('cell.toggleCheckbox')
    } else this.drag = hit.head ? this.heading(hit, event) : this.selecting(hit, event)
  }

  private async beside(rim: boolean): Promise<void> {
    if (this.editing.pointing || (this.editing.now && !(await this.editing.commit('stay')))) return
    this.session.choose(null)
    if (rim && !this.readOnly) this.asked.rim()
  }

  private extends(event: PointerEvent): boolean {
    return event.shiftKey || this.session.store.get().extending
  }

  private selecting(hit: Hit, event: PointerEvent): Drag {
    const { view } = this
    const keep = event.ctrlKey || event.metaKey ? view.ranges.map(areaName) : []
    const anchor = this.extends(event) ? view.active : ([hit.row, hit.col] as const)
    let held = ''
    const to = ({ row, col }: Hit) => {
      const range = [...keep, areaName(spanned(anchor[0], anchor[1], row, col))].join(',')
      if (range === held) return
      held = range
      void this.select({ range, active: cellName(...anchor) })
    }
    to(hit)
    const cell = cellName(...anchor)
    const up = async (after: PointerEvent) => {
      if (!(after.ctrlKey || after.metaKey) || !held.endsWith(cell)) return
      await this.session.run('selection.set', { range: held, active: cell })
      const { link } = this.view.cell
      if (link) this.asked.link(link)
    }
    return { move: to, up: (after) => void up(after) }
  }

  private heading(hit: Hit, event: PointerEvent): Drag {
    const lens = this.stage.lens()
    const first = (lines: readonly (readonly [number, number, number])[] | undefined, from: number) => lines?.find(([, start]) => start >= from)?.[0] ?? 0
    if (hit.head === 'corner') {
      void this.session.run('selection.set', { range: areaName([0, 0, LAST_ROW, LAST_COL]), active: 'A1' })
      return { move: () => undefined, up: () => undefined }
    }
    const rows = hit.head === 'row'
    const { view } = this
    const keep = event.ctrlKey || event.metaKey ? view.ranges.map(areaName) : []
    const anchor = this.extends(event) ? view.active[rows ? 0 : 1] : rows ? hit.row : hit.col
    const active = rows ? cellName(anchor, lens?.scroll[0] ? first(lens.window.cols, lens.scroll[0] + lens.window.frozen[1]) : 0) : cellName(lens?.scroll[1] ? first(lens.window.rows, lens.scroll[1] + lens.window.frozen[0]) : 0, anchor)
    const to = ({ row, col }: Hit) => {
      const area = rows ? spanned(anchor, 0, row, LAST_COL) : spanned(0, anchor, LAST_ROW, col)
      void this.select({ range: [...keep, areaName(area)].join(','), active })
    }
    to(hit)
    return { move: to, up: () => undefined }
  }

  private pointing(hit: Hit, extend: boolean): Drag {
    const anchor = extend && this.editing.now?.point ? this.editing.now.point.anchor : ([hit.row, hit.col] as const)
    const whole = hit.head
    const to = ({ row, col }: Hit) => this.editing.point(whole === 'row' ? spanned(anchor[0], 0, row, LAST_COL) : whole === 'col' ? spanned(0, anchor[1], LAST_ROW, col) : spanned(anchor[0], anchor[1], row, col), anchor)
    to(hit)
    return { move: to, up: () => undefined }
  }

  private thing(zone: Zone | null, event: PointerEvent): void {
    if (zone?.kind !== 'thing') return
    const { hit, thing } = zone
    const [x, y] = [hit.x - thing.frame[0], hit.y - thing.frame[1]]
    if (thing.kind === 'slicer' && !this.readOnly) {
      if (y < 28 && x > thing.frame[2] - 24) return void this.session.run('slicer.clear', { slicer: thing.id })
      const at = tileFrames(thing).findIndex((room) => x >= room.x && x <= room.x + room.width && y >= room.y && y <= room.y + room.height)
      const tile = thing.tiles?.[at]
      if (tile) return void this.session.run('slicer.toggle', { slicer: thing.id, value: tile[0], multi: event.ctrlKey || event.metaKey })
    }
    this.session.choose({ kind: thing.kind, id: thing.id })
    if (this.readOnly) return
    let moved = false
    this.drag = {
      move: (now) => {
        const [dx, dy] = [now.x - hit.x, now.y - hit.y]
        if (!moved && Math.hypot(dx, dy) < 3) return
        moved = true
        this.stage.moved = { thing, frame: [Math.max(0, thing.frame[0] + dx), Math.max(0, thing.frame[1] + dy), thing.frame[2], thing.frame[3]] }
        this.stage.paint()
      },
      up: () => void this.drop(thing),
    }
  }

  async drop(thing: Thing): Promise<void> {
    const { moved } = this.stage
    const lens = this.stage.lens()
    if (!moved || !lens) return
    const [x, y, width, height] = moved.frame
    const { rows, cols } = lens.window
    const row = rows.findLast(([, start]) => start <= y) ?? rows[0] ?? [0, 0, 20]
    const col = cols.findLast(([, start]) => start <= x) ?? cols[0] ?? [0, 0, 64]
    await this.session.run('object.move', { kind: thing.kind, id: thing.id, at: cellName(row[0], col[0]), dx: x - col[1], dy: y - row[1], width, height })
    this.stage.moved = null
    this.stage.paint()
  }

  private async fold(folded: boolean, rows: boolean, from: number, to: number): Promise<void> {
    const range = rows ? { rows: `${from + 1}:${to + 1}` } : { cols: areaName([0, from, LAST_ROW, to]) }
    await this.session.run(folded ? 'data.showDetail' : 'data.hideDetail', range)
  }

  async under(event: { clientX: number; clientY: number } | { x: number; y: number }): Promise<void> {
    const zone = this.zone('x' in event ? { clientX: event.x, clientY: event.y } : event)
    if (!zone) return
    if (zone.kind === 'thing') return this.session.choose({ kind: zone.thing.kind, id: zone.thing.id })
    this.session.choose(null)
    if (zone.kind === 'rim' || zone.kind === 'margin' || zone.kind === 'desk') return
    const { hit } = zone
    const { row, col, head } = hit
    const area: Area = head === 'row' ? [row, 0, row, LAST_COL] : head === 'col' ? [0, col, LAST_ROW, col] : [row, col, row, col]
    const inside = this.view.ranges.some((held) => holds(held, area[0], area[1]) && holds(held, area[2], area[3]))
    if (head !== 'corner' && !inside) await this.select({ range: areaName(area) })
  }
}
