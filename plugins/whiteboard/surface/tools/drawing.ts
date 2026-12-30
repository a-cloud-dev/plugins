import { around, away, centre, pairs, type Point, type Rect } from '../model/geometry.ts'
import { MOST_POINTS, freshId, round, thinned, type Thing } from '../model/thing.ts'
import { clear, type Desk, type Gesture, type Press } from './desk.ts'
import { BOX, made, NOTE, type Tool } from './style.ts'

const FRAME = { w: 800, h: 450 }
const LEAST = 6

export function simple(points: readonly Point[], slack: number): Point[] {
  const kept = new Set([0, points.length - 1])
  const rest: [number, number][] = [[0, points.length - 1]]
  while (rest.length > 0) {
    const [from, to] = rest.pop() ?? [0, 0]
    const [first, last] = [points[from], points[to]]
    let [far, at] = [slack, -1]
    for (let nth = from + 1; first && last && nth < to; nth += 1) {
      const point = points[nth]
      const distance = point ? away(point, first, last) : 0
      if (distance > far) [far, at] = [distance, nth]
    }
    if (at > 0) {
      kept.add(at)
      rest.push([from, at], [at, to])
    }
  }
  return points.filter((_, at) => kept.has(at))
}

export function strung(points: readonly Point[]): Pick<Thing, 'x' | 'y' | 'w' | 'h' | 'points'> {
  const { x, y, w, h } = around(points)
  return { x: round(x), y: round(y), w: round(w), h: round(h), points: points.flatMap((point) => [round(point.x - round(x)), round(point.y - round(y))]) }
}

export function stroking(desk: Desk, start: Press, tool: 'pen' | 'marker'): Gesture {
  const { editor } = desk
  const id = freshId()
  let points: Point[] = [start.at]
  const { zoom } = editor.stage.view
  const thing = (held: readonly Point[]): Thing => {
    const shape = strung(held)
    return made(tool, editor.state.looks[tool], { ...shape, points: thinned(shape.points, MOST_POINTS), id, by: editor.me })
  }
  desk.preview([thing(points)])
  return {
    move: ({ shift }, all) => {
      const last = all.at(-1)
      if (shift && last) points = [start.at, last.at]
      else for (const { at } of all) if (Math.hypot(at.x - (points.at(-1)?.x ?? 0), at.y - (points.at(-1)?.y ?? 0)) * zoom > 1) points.push(at)
      desk.preview([thing(points)])
    },
    end: () => {
      const done = thing(simple(points, 0.4 / zoom))
      editor.add([{ ...done, frame: editor.frameAt(done) }], false)
      clear(desk)
    },
    cancel: () => clear(desk),
  }
}

export function rubbing(desk: Desk, start: Press): Gesture {
  const { editor } = desk
  const gone = new Set<string>()
  const reach = 10 / editor.stage.view.zoom
  const rub = (at: Point): void => {
    desk.marks.rubbed = at
    for (const thing of editor.board.all()) {
      if (thing.kind !== 'pen' || thing.locked || gone.has(thing.id)) continue
      const points = pairs(thing.points, thing.x, thing.y)
      if (points.some((point, nth) => away(at, point, points[nth + 1] ?? point) <= reach + thing.width / 2)) gone.add(thing.id)
    }
    desk.preview([...gone].flatMap((id) => editor.board.get(id) ?? []).map((thing) => ({ ...thing, opacity: 20 })))
  }
  rub(start.at)
  return {
    move: (_, all) => all.forEach(({ at }) => rub(at)),
    end: () => {
      editor.remove(gone)
      clear(desk)
    },
    cancel: () => clear(desk),
  }
}

const boxFrom = (from: Point, to: Point, isEven: boolean): Rect => {
  const [w, h] = [Math.abs(to.x - from.x), Math.abs(to.y - from.y)]
  const [wide, high] = isEven ? [Math.max(w, h), Math.max(w, h)] : [w, h]
  return { x: to.x < from.x ? from.x - wide : from.x, y: to.y < from.y ? from.y - high : from.y, w: wide, h: high }
}

const usual = (tool: Tool, at: Point): Rect => {
  if (tool === 'text') return { x: at.x, y: at.y - 17, w: 1, h: 35 }
  const { w, h } = tool === 'note' ? { w: NOTE, h: NOTE } : tool === 'frame' ? FRAME : BOX
  return { x: at.x - w / 2, y: at.y - h / 2, w, h }
}

export function placing(desk: Desk, start: Press, tool: 'note' | 'shape' | 'text' | 'frame'): Gesture {
  const { editor } = desk
  const id = freshId()
  let rect: Rect | null = null
  const thing = (box: Rect, part: Partial<Thing> = {}): Thing => made(tool, editor.state.looks[tool], { x: round(box.x), y: round(box.y), w: round(box.w), h: round(box.h), id, by: editor.me, ...part })
  return {
    move: ({ at, shift }) => {
      rect = boxFrom(start.at, at, shift || tool === 'note')
      if (Math.max(rect.w, rect.h) * editor.stage.view.zoom > LEAST) desk.preview([thing(rect)])
      else rect = null
    },
    end: () => {
      const box = rect ?? usual(tool, start.at)
      const frame = tool === 'frame' ? null : editor.frameAt(box)
      const added = editor.add([thing(tool === 'text' ? { ...box, h: 35 } : box, { frame, ...(tool === 'text' && rect ? { fixed: true } : {}) })])
      if (tool === 'frame') adopt(desk, added[0])
      editor.used()
      clear(desk)
      if (tool !== 'shape' || !rect) editor.edit(id)
    },
    cancel: () => clear(desk),
  }
}

function adopt(desk: Desk, frame: Thing | undefined): void {
  const { editor } = desk
  if (!frame) return
  const inside = editor.board.all().filter((thing) => thing.kind !== 'frame' && thing.frame === null && editor.frameAt({ ...centre(editor.stage.bounds(thing)), w: 0, h: 0 }) === frame.id)
  editor.patch(inside.map(({ id }) => [id, { frame: frame.id }]), true)
}

export function selecting(desk: Desk, start: Press): Gesture {
  const { editor } = desk
  const before = start.shift ? editor.state.chosen : new Set<string>()
  return {
    move: ({ at }) => {
      const box = boxFrom(start.at, at, false)
      desk.marks.box = box
      const within = editor.board.all().filter((thing) => {
        const rect = editor.stage.bounds(thing)
        const isWhole = rect.x >= box.x && rect.y >= box.y && rect.x + rect.w <= box.x + box.w && rect.y + rect.h <= box.y + box.h
        return !thing.locked && (isWhole || (thing.kind !== 'frame' && thing.kind !== 'line' && thing.kind !== 'pen' && rect.x <= box.x + box.w && rect.x + rect.w >= box.x && rect.y <= box.y + box.h && rect.y + rect.h >= box.y))
      })
      const groups = new Set(within.flatMap(({ groups: held }) => held.at(-1) ?? []))
      editor.choose([...before, ...editor.board.all().flatMap((thing) => (within.includes(thing) || groups.has(thing.groups.at(-1) ?? '') ? [thing.id] : []))])
    },
    end: () => clear(desk),
    cancel: () => clear(desk),
  }
}
