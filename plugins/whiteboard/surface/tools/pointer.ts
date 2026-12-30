import type { Point } from '../model/geometry.ts'
import { toBoard, zoomed } from '../draw/view.ts'
import { bending, grow, joining, bindAt } from './joining.ts'
import type { Desk, Gesture, Press } from './desk.ts'
import { placing, rubbing, selecting, stroking } from './drawing.ts'
import { cursorOf, frameOf, gripAt, type Grip } from './handles.ts'
import { moving, sizing, turning } from './moving.ts'

type Told = { readonly onPoint: (at: Point | null) => void; readonly onComment: (at: Point) => void; readonly onMenu: (event: MouseEvent) => void; readonly onPanned: () => void; readonly onTap: (id: string) => boolean }
type Held = { gesture: Gesture | null; readonly start: Press; begin: (() => Gesture | null) | null; tap: (() => void) | null; readonly far: number }

const LINE_HEIGHT = 16
const PEN_MS = 1200

export class Pointer {
  private there = new Map<number, Point>()
  private held: Held | null = null
  private pinch: { far: number; middle: Point } | null = null
  private hasPen = false
  private isSpace = false
  private lastTap = { at: 0, x: 0, y: 0 }
  private penAt = 0

  constructor(private host: HTMLElement, private desk: Desk, private told: Told) {
    host.addEventListener('pointerdown', (event) => this.down(event))
    host.addEventListener('pointermove', (event) => this.move(event))
    host.addEventListener('pointerup', (event) => this.up(event))
    host.addEventListener('pointercancel', (event) => this.up(event, true))
    host.addEventListener('pointerleave', () => this.told.onPoint(null))
    host.addEventListener('touchstart', (event) => event.preventDefault(), { passive: false })
    host.addEventListener('wheel', (event) => this.wheel(event), { passive: false })
    addEventListener('wheel', (event) => event.ctrlKey && event.preventDefault(), { passive: false })
    host.addEventListener('contextmenu', (event) => {
      event.preventDefault()
      if (event.button === 2 && !event.ctrlKey) this.menu(event)
    })
  }

  get isTouch(): boolean {
    return matchMedia('(pointer: coarse)').matches
  }

  space(isDown: boolean): void {
    this.isSpace = isDown
    this.cursor()
  }

  stop(): boolean {
    const isBusy = this.held?.gesture !== null && this.held !== null
    this.held?.gesture?.cancel()
    this.held = null
    return isBusy
  }

  private press(event: PointerEvent | MouseEvent, isTouch = false): Press {
    const box = this.host.getBoundingClientRect()
    const screen = { x: event.clientX - box.left, y: event.clientY - box.top }
    return { screen, at: toBoard(screen, this.desk.editor.stage.view), shift: event.shiftKey, alt: event.altKey, mod: event.ctrlKey || event.metaKey, isTouch }
  }

  private down(event: PointerEvent): void {
    const isTouch = event.pointerType === 'touch'
    if (event.pointerType === 'pen') this.pen()
    if (isTouch && Date.now() - this.penAt < PEN_MS) return
    const press = this.press(event, isTouch)
    this.there.set(event.pointerId, press.screen)
    this.host.setPointerCapture(event.pointerId)
    if (isTouch && this.there.size === 2) return this.pinched()
    if (this.there.size > 1 || event.button === 2) return
    const { editor } = this.desk
    if (editor.state.editing) editor.edit(null)
    this.host.focus({ preventScroll: true })
    this.held = this.begun(press, event)
  }

  private pen(): void {
    this.hasPen = true
    this.penAt = Date.now()
  }

  private begun(start: Press, event: PointerEvent): Held {
    const { editor } = this.desk
    const { tool } = editor.state
    const far = start.isTouch ? 8 : 3
    const isPanning = event.button === 1 || this.isSpace || tool === 'hand' || (start.isTouch && this.hasPen && tool !== 'select')
    if (isPanning) return { start, far: 0, begin: () => this.panning(start), gesture: null, tap: null }
    if (tool === 'select') return this.grabbed(start, far)
    if (tool === 'comment') return { start, far, begin: () => (start.isTouch ? this.panning(start) : null), gesture: null, tap: () => this.told.onComment(start.at) }
    if (tool === 'pen' || tool === 'marker') return { start, far: 0, begin: null, gesture: stroking(this.desk, start, tool), tap: null }
    if (tool === 'eraser') return { start, far: 0, begin: null, gesture: rubbing(this.desk, start), tap: null }
    if (tool === 'line') return { start, far: 0, begin: null, gesture: joining(this.desk, start), tap: null }
    return { start, far: 0, begin: null, gesture: placing(this.desk, start, tool), tap: null }
  }

  private grabbed(start: Press, far: number): Held {
    const { editor } = this.desk
    const frame = frameOf(editor, start.isTouch)
    const grip = gripAt(frame, start.screen, start.isTouch ? 22 : 9)
    if (grip) return this.gripped(start, grip, far)
    const thing = editor.at(start.at, start.isTouch ? 14 : 6)
    const isChosen = thing !== undefined && editor.state.chosen.has(thing.id)
    if (!thing) return { start, far, gesture: null, begin: () => (start.isTouch ? this.panning(start) : selecting(this.desk, start)), tap: () => this.inside(start) }
    if (!isChosen && !start.isTouch && !start.shift) editor.choose(editor.whole(thing.id))
    const mayMove = editor.state.writes && !thing.locked && (isChosen || !start.isTouch)
    return { start, far, gesture: null, begin: () => (mayMove ? moving(this.desk, start) : start.isTouch ? this.panning(start) : selecting(this.desk, start)), tap: () => this.tapped(start, thing.id, isChosen) }
  }

  private inside(start: Press): void {
    const { editor } = this.desk
    const thing = editor.within(start.at)
    this.tapped(start, thing?.id ?? null, thing !== undefined && editor.state.chosen.has(thing.id))
  }

  private gripped(start: Press, grip: Grip, far: number): Held {
    const { editor } = this.desk
    const [first] = editor.chosen
    const begin = (): Gesture | null => {
      if (!first) return null
      if (grip.kind === 'size') return sizing(this.desk, start, grip.handle)
      if (grip.kind === 'turn') return turning(this.desk)
      if (grip.kind === 'joint' || grip.kind === 'bend') return bending(this.desk, first, grip.at, grip.kind === 'bend')
      return joining(this.desk, start, { id: first.id, fx: (grip.side.x + 1) / 2, fy: (grip.side.y + 1) / 2 })
    }
    return { start, far, gesture: null, begin, tap: () => (first && grip.kind === 'grow' ? grow(this.desk, first, grip.side) : undefined) }
  }

  private tapped(start: Press, id: string | null, wasChosen = false): void {
    const { editor } = this.desk
    const { x, y } = start.screen
    const isTwice = Date.now() - this.lastTap.at < 400 && Math.hypot(x - this.lastTap.x, y - this.lastTap.y) < 12
    this.lastTap = { at: isTwice ? 0 : Date.now(), x, y }
    if (id === null) {
      if (!start.shift) editor.choose([])
      if (isTwice && editor.state.writes) {
        editor.store.set({ tool: 'text' })
        placing(this.desk, start, 'text').end(start)
      }
      return
    }
    if (this.told.onTap(id)) return
    if (isTwice) {
      editor.choose([id])
      return editor.edit(id)
    }
    const ids = editor.whole(id)
    if (!start.shift) return editor.choose(ids)
    const next = new Set(editor.state.chosen)
    for (const one of ids) if (wasChosen) next.delete(one); else next.add(one)
    editor.choose(next)
  }

  private panning(start: Press): Gesture {
    const { stage } = this.desk.editor
    const { view } = stage
    this.told.onPanned()
    this.host.style.cursor = 'grabbing'
    return {
      move: ({ screen }) => stage.look({ zoom: view.zoom, x: view.x - (screen.x - start.screen.x) / view.zoom, y: view.y - (screen.y - start.screen.y) / view.zoom }),
      end: () => this.cursor(),
      cancel: () => this.cursor(),
    }
  }

  private pinched(): void {
    this.held?.gesture?.cancel()
    this.held = null
    const [first, second] = [...this.there.values()]
    if (first && second) this.pinch = { far: Math.hypot(first.x - second.x, first.y - second.y), middle: { x: (first.x + second.x) / 2, y: (first.y + second.y) / 2 } }
    this.told.onPanned()
  }

  private pinching(): void {
    const { stage } = this.desk.editor
    const before = this.pinch
    this.pinched()
    if (!before || !this.pinch) return
    const { zoom, x, y } = stage.view
    const moved = { zoom, x: x - (this.pinch.middle.x - before.middle.x) / zoom, y: y - (this.pinch.middle.y - before.middle.y) / zoom }
    stage.look(zoomed(moved, zoom * (this.pinch.far / Math.max(1, before.far)), this.pinch.middle))
  }

  private move(event: PointerEvent): void {
    const press = this.press(event, event.pointerType === 'touch')
    if (event.pointerType === 'pen') this.pen()
    this.told.onPoint(press.at)
    if (this.there.has(event.pointerId)) this.there.set(event.pointerId, press.screen)
    if (this.pinch) return this.there.size > 1 ? this.pinching() : undefined
    const { held } = this
    if (!held) return this.cursor(press)
    if (!this.there.has(event.pointerId)) return
    if (!held.gesture) {
      if (Math.hypot(press.screen.x - held.start.screen.x, press.screen.y - held.start.screen.y) <= held.far) return
      held.gesture = held.begin?.() ?? null
      held.begin = null
      held.tap = null
    }
    const all = event.getCoalescedEvents?.() ?? []
    held.gesture?.move(press, all.length > 0 ? all.map((one) => this.press(one, press.isTouch)) : [press])
  }

  private up(event: PointerEvent, isLost = false): void {
    this.there.delete(event.pointerId)
    if (this.pinch) {
      if (this.there.size === 0) this.pinch = null
      return
    }
    const { held } = this
    if (!held || this.there.size > 0) return
    this.held = null
    const press = this.press(event, event.pointerType === 'touch')
    if (isLost) held.gesture?.cancel()
    else if (held.gesture) held.gesture.end(press)
    else held.tap?.()
    this.cursor(press)
  }

  private menu(event: MouseEvent): void {
    const { editor } = this.desk
    const press = this.press(event)
    const thing = editor.at(press.at)
    if (thing && !editor.state.chosen.has(thing.id)) editor.choose(editor.whole(thing.id))
    if (!thing) editor.choose([])
    this.told.onMenu(event)
  }

  hold(event: PointerEvent): void {
    this.menu(event)
  }

  private wheel(event: WheelEvent): void {
    event.preventDefault()
    const { editor } = this.desk
    const { stage } = editor
    const scale = event.deltaMode === 1 ? LINE_HEIGHT : 1
    this.told.onPanned()
    if (event.ctrlKey || event.metaKey) return editor.zoom(Math.exp((-Math.max(-60, Math.min(60, event.deltaY * scale))) / 150), this.press(event).screen)
    const [dx, dy] = event.shiftKey && event.deltaX === 0 ? [event.deltaY, 0] : [event.deltaX, event.deltaY]
    stage.look({ ...stage.view, x: stage.view.x + (dx * scale) / stage.view.zoom, y: stage.view.y + (dy * scale) / stage.view.zoom })
  }

  cursor(press?: Press): void {
    const { editor, marks } = this.desk
    const { tool } = editor.state
    if (this.isSpace || tool === 'hand') return void (this.host.style.cursor = 'grab')
    if (tool !== 'select') {
      this.host.style.cursor = tool === 'text' ? 'text' : tool === 'eraser' ? 'none' : 'crosshair'
      if (press && tool === 'line') marks.target = bindAt(this.desk, press.at, null)?.id ?? null
      if (press && tool === 'eraser') marks.rubbed = press.at
      return editor.stage.soon()
    }
    marks.rubbed = null
    if (!press || press.isTouch) return void (this.host.style.cursor = 'default')
    const frame = frameOf(editor, false)
    const grip = gripAt(frame, press.screen, 9)
    this.host.style.cursor = grip ? cursorOf(grip, frame?.angle ?? 0) : editor.at(press.at) ? 'move' : 'default'
  }
}
