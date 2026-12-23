import { useEffect, useRef, useState, type PointerEvent } from 'react'
import { useWords } from '../core/words.ts'
import type { Lens } from './lens.ts'
import type { Model } from './model.ts'
import type { Place } from './types.ts'

type Rect = { x: number; y: number; w: number; h: number }
type Edges = readonly [left: number, top: number, right: number, bottom: number]

const LEAST = 6
const GRIPS = ['nw', 'n', 'ne', 'e', 'se', 's', 'sw', 'w'] as const

export const wholeOf = ({ x, y, w, h }: Rect, [left, top, right, bottom]: Edges): Rect => {
  const [wide, high] = [w / (1 - left - right), h / (1 - top - bottom)]
  return { x: x - left * wide, y: y - top * high, w: wide, h: high }
}

export function dragged(rect: Rect, whole: Rect, grip: string, dx: number, dy: number): Rect {
  let [left, top, right, bottom] = [rect.x, rect.y, rect.x + rect.w, rect.y + rect.h]
  const within = (value: number, least: number, most: number) => Math.min(most, Math.max(least, value))
  if (grip === 'move') {
    const x = within(left + dx, whole.x, whole.x + whole.w - rect.w)
    const y = within(top + dy, whole.y, whole.y + whole.h - rect.h)
    return { ...rect, x, y }
  }
  if (grip.includes('w')) left = within(left + dx, whole.x, right - LEAST)
  if (grip.includes('e')) right = within(right + dx, left + LEAST, whole.x + whole.w)
  if (grip.includes('n')) top = within(top + dy, whole.y, bottom - LEAST)
  if (grip.includes('s')) bottom = within(bottom + dy, top + LEAST, whole.y + whole.h)
  return { x: left, y: top, w: right - left, h: bottom - top }
}

export function cutBy(rect: Rect, whole: Rect): Edges {
  const share = (value: number) => Math.max(0, Math.round(value * 1e6) / 1e6)
  return [share((rect.x - whole.x) / whole.w), share((rect.y - whole.y) / whole.h), share((whole.x + whole.w - rect.x - rect.w) / whole.w), share((whole.y + whole.h - rect.y - rect.h) / whole.h)]
}

export function settled(rect: Rect, { x, y, w, h, rot }: Place): Rect {
  const angle = (rot * Math.PI) / 180
  const [ax, ay] = [x + w / 2, y + h / 2]
  const [dx, dy] = [rect.x + rect.w / 2 - ax, rect.y + rect.h / 2 - ay]
  const [cx, cy] = [ax + dx * Math.cos(angle) - dy * Math.sin(angle), ay + dx * Math.sin(angle) + dy * Math.cos(angle)]
  return { ...rect, x: cx - rect.w / 2, y: cy - rect.h / 2 }
}

export const edgesOf = (model: Model): Edges => (model.state.status.shape?.data.kind as { fill?: { crop?: Edges } } | undefined)?.fill?.crop ?? [0, 0, 0, 0]

const flipped = ([left, top, right, bottom]: Edges, { flipH, flipV }: Place): Edges => [flipH ? right : left, flipV ? bottom : top, flipH ? left : right, flipV ? top : bottom]

export function cropSteps(place: Place, rect: Rect, edges: Edges) {
  const [left, top, right, bottom] = flipped(edges, place)
  return [['picture.crop', { left, top, right, bottom }] as const, ['shape.setBounds', { ...settled(rect, place) }] as const]
}

export function Crop({ model, place, lens }: { model: Model; place: Place; lens: Lens }) {
  const say = useWords()
  const { session, change } = model
  const canvas = useRef<HTMLCanvasElement>(null)
  const start = { x: place.x, y: place.y, w: place.w, h: place.h }
  const whole = wholeOf(start, flipped(edgesOf(model), place))
  const [rect, setRect] = useState<Rect>(start)
  const held = useRef<{ x: number; y: number; grip: string; rect: Rect } | null>(null)
  const latest = useRef(rect)
  latest.current = rect
  const done = (keep: boolean) => {
    change({ cropping: false })
    if (keep && JSON.stringify(latest.current) !== JSON.stringify(start)) void session.together(cropSteps(place, latest.current, cutBy(latest.current, whole)))
  }
  useEffect(() => {
    const steps = [['picture.crop', { left: 0, top: 0, right: 0, bottom: 0 }], ['shape.rotate', { deg: 0 }], ['shape.setBounds', { ...whole }]]
    void session.picture('office.together', { steps }, [whole.x, whole.y, whole.w, whole.h], Math.min(1200, whole.w * lens.scale * devicePixelRatio)).then((picture) => {
      if (!picture || !canvas.current) return
      canvas.current.width = picture.width
      canvas.current.height = picture.height
      canvas.current.getContext('2d')?.putImageData(picture, 0, 0)
    })
    const press = (event: KeyboardEvent) => {
      if (event.key !== 'Enter' && event.key !== 'Escape') return
      event.preventDefault()
      event.stopPropagation()
      done(event.key === 'Enter')
    }
    addEventListener('keydown', press, true)
    return () => removeEventListener('keydown', press, true)
  }, [])
  const at = ({ x, y, w, h }: Rect, from: Rect | null) => ({ left: (x - (from?.x ?? 0)) * lens.scale + (from ? 0 : lens.left), top: (y - (from?.y ?? 0)) * lens.scale + (from ? 0 : lens.top), width: w * lens.scale, height: h * lens.scale })
  const move = (event: PointerEvent) => {
    if (!held.current) return
    const angle = (-place.rot * Math.PI) / 180
    const [dx, dy] = [(event.clientX - held.current.x) / lens.scale, (event.clientY - held.current.y) / lens.scale]
    setRect(dragged(held.current.rect, whole, held.current.grip, dx * Math.cos(angle) - dy * Math.sin(angle), dx * Math.sin(angle) + dy * Math.cos(angle)))
  }
  const origin = `${(place.x + place.w / 2 - whole.x) * lens.scale}px ${(place.y + place.h / 2 - whole.y) * lens.scale}px`
  return (
    <div className="cropping" onMouseDown={(event) => event.preventDefault()} onPointerDown={(event) => (event.stopPropagation(), event.target === event.currentTarget && done(true))}>
      <div style={{ ...at(whole, null), transform: `rotate(${place.rot}deg)`, transformOrigin: origin }}>
        <canvas ref={canvas} aria-hidden />
        <div
          className="cut"
          style={at(rect, whole)}
          onPointerMove={move}
          onPointerUp={() => (held.current = null)}
          onPointerDown={(event) => {
            const grip = (event.target as HTMLElement).dataset.grip ?? 'move'
            event.currentTarget.setPointerCapture(event.pointerId)
            held.current = { x: event.clientX, y: event.clientY, grip, rect }
          }}
          onDoubleClick={() => done(true)}
        >
          {GRIPS.map((grip) => (
            <i key={grip} className={grip} data-grip={grip} />
          ))}
        </div>
      </div>
      <p role="status">{say(['Drag the edges. Enter crops, Esc cancels.', 'Ziehe die Kanten. Enter schneidet zu, Esc bricht ab.'])}</p>
    </div>
  )
}
