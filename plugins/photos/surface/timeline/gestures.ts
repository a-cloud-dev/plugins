import { swipeOf, WHOLE, zoomed, kept, type Swipe, type View } from './zoom.ts'

type Point = { x: number; y: number }

export type Gestures = { reset: () => void; zoom: (by: number) => void }

const distance = (one: Point, two: Point) => Math.hypot(one.x - two.x, one.y - two.y)

export function gesturesOn(stage: HTMLElement, target: () => HTMLElement | null, onSwipe: (swipe: Swipe) => void): Gestures {
  let view: View = WHOLE
  const held = new Map<number, Point>()
  let began: Point | undefined
  let spread = 0

  const box = () => ({ width: stage.clientWidth, height: stage.clientHeight })
  const fromMiddle = ({ clientX, clientY }: { clientX: number; clientY: number }): Point => {
    const { left, top, width, height } = stage.getBoundingClientRect()
    return { x: clientX - left - width / 2, y: clientY - top - height / 2 }
  }
  const apply = (next: View, offset: Point = { x: 0, y: 0 }) => {
    view = next
    const element = target()
    if (element) element.style.transform = `translate(${view.x + offset.x}px, ${view.y + offset.y}px) scale(${view.scale})`
    stage.classList.toggle('near', view.scale > 1)
  }
  const pinch = () => {
    const [one, two] = [...held.values()]
    if (!one || !two) return
    const now = distance(one, two)
    if (spread > 0) apply(zoomed(view, now / spread, { x: (one.x + two.x) / 2, y: (one.y + two.y) / 2 }, box()))
    spread = now
  }

  stage.addEventListener('wheel', (event) => {
    if (!target()) return
    event.preventDefault()
    apply(zoomed(view, Math.exp(-event.deltaY / 300), fromMiddle(event), box()))
  }, { passive: false })
  stage.addEventListener('dblclick', (event) => target() && apply(view.scale > 1 ? WHOLE : zoomed(view, 2.5, fromMiddle(event), box())))
  stage.addEventListener('pointerdown', (event) => {
    if (event.target instanceof Element && event.target.closest('button, video')) return
    stage.setPointerCapture(event.pointerId)
    held.set(event.pointerId, fromMiddle(event))
    began = held.size === 1 ? fromMiddle(event) : undefined
    spread = 0
  })
  stage.addEventListener('pointermove', (event) => {
    const before = held.get(event.pointerId)
    if (!before) return
    const now = fromMiddle(event)
    held.set(event.pointerId, now)
    if (held.size === 2) return pinch()
    if (view.scale > 1) apply(kept({ ...view, x: view.x + now.x - before.x, y: view.y + now.y - before.y }, box()))
    else if (began) apply(view, { x: now.x - began.x, y: Math.max(0, now.y - began.y) })
  })
  const release = (event: PointerEvent) => {
    const now = held.get(event.pointerId)
    held.delete(event.pointerId)
    if (!now || view.scale > 1) return
    const swipe = began && event.type === 'pointerup' ? swipeOf(now.x - began.x, now.y - began.y) : null
    began = undefined
    apply(WHOLE)
    if (swipe) onSwipe(swipe)
  }
  stage.addEventListener('pointerup', release)
  stage.addEventListener('pointercancel', release)

  return { reset: () => apply(WHOLE), zoom: (by) => apply(zoomed(view, by, { x: 0, y: 0 }, box())) }
}
