import { make } from '../timeline/types.ts'
import { CORNERS, EDGES, moved, pulled, type Frame, type Grip } from './frame.ts'

const STEP = 0.01
const LARGE_STEP = 0.05
const KEYS: Readonly<Record<string, readonly [number, number]>> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }

type Holder = { frame: () => Frame; shape: () => number | undefined; labels: { move: string; pull: string }; onChange: (frame: Frame) => void }

export type Box = { root: HTMLElement; draw: () => void }

export function boxOf(area: HTMLElement, { frame, shape, labels, onChange }: Holder): Box {
  const root = make('div', 'frame')
  root.tabIndex = 0
  root.setAttribute('role', 'group')
  root.setAttribute('aria-label', labels.move)

  const hold = (element: HTMLElement, change: (from: Frame, across: number, down: number) => Frame) => {
    element.addEventListener('pointerdown', (event) => {
      event.preventDefault()
      event.stopPropagation()
      element.setPointerCapture(event.pointerId)
      element.focus()
      const from = frame()
      const { width, height } = area.getBoundingClientRect()
      const move = ({ clientX, clientY }: PointerEvent) => onChange(change(from, (clientX - event.clientX) / width, (clientY - event.clientY) / height))
      const stop = () => {
        element.removeEventListener('pointermove', move)
        element.removeEventListener('pointerup', stop)
        element.removeEventListener('pointercancel', stop)
      }
      element.addEventListener('pointermove', move)
      element.addEventListener('pointerup', stop)
      element.addEventListener('pointercancel', stop)
    })
    element.addEventListener('keydown', (event) => {
      const way = KEYS[event.key]
      if (!way) return
      event.preventDefault()
      event.stopPropagation()
      const step = event.shiftKey ? LARGE_STEP : STEP
      onChange(change(frame(), way[0] * step, way[1] * step))
    })
  }
  const gripOf = (grip: Grip) => {
    const made = make('button', `grip ${grip.join(' ')}`)
    made.type = 'button'
    made.setAttribute('aria-label', labels.pull)
    hold(made, (from, across, down) => pulled(from, grip, across, down, shape()))
    return made
  }
  hold(root, moved)
  const edges = EDGES.map(gripOf)
  root.append(...edges, ...CORNERS.map(gripOf))

  return {
    root,
    draw: () => {
      const { left, top, width, height } = frame()
      Object.assign(root.style, { left: `${left * 100}%`, top: `${top * 100}%`, width: `${width * 100}%`, height: `${height * 100}%` })
      for (const edge of edges) edge.hidden = shape() !== undefined
    },
  }
}
