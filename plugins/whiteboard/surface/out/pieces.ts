import { grown, united, type Rect } from '../model/geometry.ts'
import { reading } from '../model/arrange.ts'
import type { Thing } from '../model/thing.ts'
import type { Stage } from '../draw/stage.ts'

export type Piece = { readonly name: string; readonly rect: Rect }

const EDGE = 24
const TITLE_ROOM = 26

const isFrame = ({ kind }: Thing): boolean => kind === 'frame'

export function whole(things: readonly Thing[], bounds: (thing: Thing) => Rect): Piece | null {
  if (things.length === 0) return null
  const rects = things.map((thing) => {
    const { x, y, w, h } = bounds(thing)
    return isFrame(thing) ? { x, y: y - TITLE_ROOM, w, h: h + TITLE_ROOM } : { x, y, w, h }
  })
  return { name: '', rect: grown(united(rects), EDGE) }
}

export function pages(stage: Pick<Stage, 'bounds'>, things: readonly Thing[]): readonly Piece[] {
  const frames = reading(things.filter(isFrame)).filter(({ w, h }) => w >= 1 && h >= 1)
  if (frames.length > 0) return frames.map(({ text, x, y, w, h }) => ({ name: text, rect: { x, y, w, h } }))
  const all = whole(things, (thing) => stage.bounds(thing))
  return all ? [all] : []
}
