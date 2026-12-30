import { keepsShape, rotated, scaled, shifted, snapped, stretched, stretchedAlone, type Handle, type Patches } from '../model/arrange.ts'
import { centre, meets, type Point, type Rect } from '../model/geometry.ts'
import type { Thing } from '../model/thing.ts'
import { part } from '../draw/view.ts'
import { clear, type Desk, type Gesture, type Press } from './desk.ts'
import { copies } from './editor.ts'

const NEAR = 6
const MOST_NEIGHBOURS = 300
const QUARTER = Math.PI / 12

const patched = (things: readonly Thing[], patches: Patches): Thing[] => things.map((thing) => ({ ...thing, ...patches.get(thing.id) }))

function neighbours(desk: Desk, moving: ReadonlySet<string>): Rect[] {
  const { stage } = desk.editor
  const seen = part(stage.view, stage.w, stage.h)
  const rects: Rect[] = []
  for (const thing of stage.row()) {
    if (rects.length >= MOST_NEIGHBOURS) break
    if (moving.has(thing.id) || thing.kind === 'line' || thing.kind === 'pen') continue
    const rect = stage.bounds(thing)
    if (meets(rect, seen)) rects.push(rect)
  }
  return rects
}

function framed(desk: Desk, things: readonly Thing[], patches: Patches): Patches {
  const moving = new Set(things.map(({ id }) => id))
  const next: Patches = new Map(patches)
  for (const thing of patched(things, patches)) {
    if (thing.kind === 'frame' || (thing.frame !== null && moving.has(thing.frame))) continue
    const frame = desk.editor.frameAt(desk.editor.stage.bounds(thing))
    if (frame !== thing.frame) next.set(thing.id, { ...next.get(thing.id), frame })
  }
  return next
}

export function moving(desk: Desk, start: Press): Gesture {
  const { editor } = desk
  const things = editor.withContents(editor.chosen).filter(({ locked }) => !locked)
  const rect = editor.rectOf(things)
  const others = neighbours(desk, new Set(things.map(({ id }) => id)))
  let patches: Patches = new Map()
  let by: Point = { x: 0, y: 0 }
  let isCopying = start.alt
  editor.store.set({ isMoving: true })
  const end = (): void => {
    editor.store.set({ isMoving: false })
    clear(desk)
  }
  return {
    move: ({ at, shift, mod, alt }) => {
      let [dx, dy] = [at.x - start.at.x, at.y - start.at.y]
      if (shift && Math.abs(dx) > Math.abs(dy)) dy = 0
      else if (shift) dx = 0
      const snap = mod ? null : snapped({ ...rect, x: rect.x + dx, y: rect.y + dy }, others, NEAR / editor.stage.view.zoom)
      by = { x: dx + (snap && !(shift && dx === 0) ? snap.dx : 0), y: dy + (snap && !(shift && dy === 0) ? snap.dy : 0) }
      isCopying = alt
      patches = shifted(things, by.x, by.y)
      desk.marks.guides = snap?.guides ?? []
      desk.preview(isCopying ? patched(things, patches).map((thing) => ({ ...thing, id: `copy-${thing.id}` })) : patched(things, patches))
    },
    end: () => {
      if (isCopying) editor.add(copies(things, by.x, by.y))
      else editor.patch(framed(desk, things, patches))
      end()
    },
    cancel: end,
  }
}

export function sizing(desk: Desk, start: Press, handle: Handle): Gesture {
  const { editor } = desk
  const things = editor.chosen.filter(({ locked }) => !locked)
  const [first] = things
  const rect = editor.rectOf(things)
  const isAlone = things.length === 1 && first?.kind !== 'pen'
  const isCorner = handle.x !== 0 && handle.y !== 0
  let patches: Patches = new Map()
  return {
    move: ({ at, shift, alt }) => {
      const by = { x: at.x - start.at.x, y: at.y - start.at.y }
      const isEven = things.some(keepsShape) || (isCorner && (things.some(({ kind }) => kind === 'text') || shift))
      if (isAlone && first) patches = new Map([[first.id, stretchedAlone(first, handle, by, isEven, alt)]])
      else patches = scaled(things, rect, stretched(rect, handle, by, isEven || things.some(({ angle }) => angle !== 0), alt))
      desk.preview(patched(things, patches))
    },
    end: () => {
      editor.patch(patches)
      clear(desk)
    },
    cancel: () => clear(desk),
  }
}

export function turning(desk: Desk): Gesture {
  const { editor } = desk
  const things = editor.withContents(editor.chosen).filter(({ locked, kind }) => !locked && kind !== 'frame')
  const about = centre(editor.rectOf(things))
  const [alone] = things.length === 1 ? things : []
  let patches: Patches = new Map()
  return {
    move: ({ at, shift, mod }) => {
      const wanted = Math.atan2(at.x - about.x, about.y - at.y)
      const base = alone?.angle ?? 0
      const free = wanted - base
      const step = shift ? Math.round(wanted / QUARTER) * QUARTER - base : free
      const straight = Math.round(wanted / (Math.PI / 2)) * (Math.PI / 2)
      const angle = !mod && !shift && Math.abs(wanted - straight) < 0.05 ? straight - base : step
      patches = rotated(things, about, angle)
      desk.preview(patched(things, patches))
    },
    end: () => {
      editor.patch(patches)
      clear(desk)
    },
    cancel: () => clear(desk),
  }
}
