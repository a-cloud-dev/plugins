import { CropBox } from '../ui/CropBox.tsx'
import { cutBy, flipped, wholeOf, type Edges, type Rect } from '../ui/crop.ts'
import type { Lens } from './lens.ts'
import type { Model } from './model.ts'
import type { Place } from './types.ts'

export function settled(rect: Rect, { x, y, w, h, rot }: Place): Rect {
  const angle = (rot * Math.PI) / 180
  const [ax, ay] = [x + w / 2, y + h / 2]
  const [dx, dy] = [rect.x + rect.w / 2 - ax, rect.y + rect.h / 2 - ay]
  const [cx, cy] = [ax + dx * Math.cos(angle) - dy * Math.sin(angle), ay + dx * Math.sin(angle) + dy * Math.cos(angle)]
  return { ...rect, x: cx - rect.w / 2, y: cy - rect.h / 2 }
}

export const edgesOf = (model: Model): Edges => (model.state.status.shape?.data.kind as { fill?: { crop?: Edges } } | undefined)?.fill?.crop ?? [0, 0, 0, 0]

export function cropSteps(place: Place, rect: Rect, edges: Edges) {
  const [left, top, right, bottom] = flipped(edges, place.flipH, place.flipV)
  return [['picture.crop', { left, top, right, bottom }] as const, ['shape.setBounds', { ...settled(rect, place) }] as const]
}

export function Crop({ model, place, lens }: { model: Model; place: Place; lens: Lens }) {
  const { session, change } = model
  const start = { x: place.x, y: place.y, w: place.w, h: place.h }
  const whole = wholeOf(start, flipped(edgesOf(model), place.flipH, place.flipV))
  const steps = [['picture.crop', { left: 0, top: 0, right: 0, bottom: 0 }], ['shape.rotate', { deg: 0 }], ['shape.setBounds', { ...whole }]]
  const picture = () => session.picture('office.together', { steps }, [whole.x, whole.y, whole.w, whole.h], Math.min(1200, whole.w * lens.scale * devicePixelRatio))
  const done = (rect: Rect | null) => {
    change({ cropping: false })
    if (rect) void session.together(cropSteps(place, rect, cutBy(rect, whole)))
  }
  return <CropBox start={start} whole={whole} turned={place.rot} lens={lens} picture={picture} onDone={done} />
}
