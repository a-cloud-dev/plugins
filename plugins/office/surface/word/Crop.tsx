import { CropBox } from '../ui/CropBox.tsx'
import { cutBy, flipped, wholeOf, type Edges, type Rect } from '../ui/crop.ts'
import type { Cropping, FrameState } from './model.ts'
import { cssScale } from './painter.ts'
import type { Placed } from './places.ts'
import type { Framed, WordSession } from './session.ts'

type Props = { session: WordSession; held: Cropping; object: Framed; at: Placed; css: number; left: number; onDone: () => void }

const MOST = 1600
const BESIDE = 72

export function cropped(rect: Rect, whole: Rect, [across, down]: Cropping['flipped']) {
  const [left, top, right, bottom] = flipped(cutBy(rect, whole), across, down)
  return { left, top, right, bottom, width: rect.w, height: rect.h }
}

export function sized([left, top, right, bottom]: Edges, { crop, size }: Pick<Cropping, 'crop' | 'size'>) {
  const whole = wholeOf({ x: 0, y: 0, w: size[0], h: size[1] }, crop)
  return { left, top, right, bottom, width: whole.w * (1 - left - right), height: whole.h * (1 - top - bottom) }
}

export const uncropped = ({ before }: FrameState): Partial<FrameState> => ({ cropping: null, before: null, ...before })

export function fitting({ crop, size }: Pick<Cropping, 'crop' | 'size'>, width: number, zoom: number): number {
  const { w } = wholeOf({ x: 0, y: 0, w: size[0], h: size[1] }, crop)
  return Math.min(zoom, Math.max(0.1, (width - BESIDE) / cssScale(w)))
}

export function Crop({ session, held, object, at, css, left, onDone }: Props) {
  const start = { x: 0, y: 0, w: held.size[0], h: held.size[1] }
  const whole = wholeOf(start, flipped(held.crop, ...held.flipped))
  const picture = () => {
    const [wide, high] = [whole.w, whole.h].map((side) => side * css * devicePixelRatio) as [number, number]
    const less = Math.min(1, MOST / Math.max(wide, high))
    return session.wholePicture(Math.round(wide * less), Math.round(high * less))
  }
  const done = (rect: Rect | null) => {
    onDone()
    if (rect) void session.run('picture.crop', cropped(rect, whole, held.flipped))
  }
  return <CropBox start={start} whole={whole} lens={{ scale: css, left: left + at.left + object.x * css, top: at.top + object.y * css }} picture={picture} onDone={done} />
}
