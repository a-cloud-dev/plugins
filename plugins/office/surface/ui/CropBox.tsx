import { Check, X } from 'lucide-react'
import { useEffect, useRef, useState, type PointerEvent } from 'react'
import { useWords } from '../core/words.ts'
import { dragged, type Rect } from './crop.ts'

type Lens = { scale: number; left: number; top: number }
type Props = { start: Rect; whole: Rect; turned?: number; lens: Lens; picture: () => Promise<ImageData | null>; onDone: (rect: Rect | null) => void }

const GRIPS = ['nw', 'n', 'ne', 'e', 'se', 's', 'sw', 'w'] as const
const STEPS: Readonly<Record<string, readonly [number, number]>> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }

export function CropBox({ start, whole, turned = 0, lens, picture, onDone }: Props) {
  const say = useWords()
  const canvas = useRef<HTMLCanvasElement>(null)
  const [rect, setRect] = useState<Rect>(start)
  const held = useRef<{ x: number; y: number; grip: string; rect: Rect } | null>(null)
  const latest = useRef(rect)
  latest.current = rect
  const done = (keep: boolean) => onDone(keep && JSON.stringify(latest.current) !== JSON.stringify(start) ? latest.current : null)
  useEffect(() => {
    void picture().then((drawn) => {
      if (!drawn || !canvas.current) return
      canvas.current.width = drawn.width
      canvas.current.height = drawn.height
      canvas.current.getContext('2d')?.putImageData(drawn, 0, 0)
    })
    const press = (event: KeyboardEvent) => {
      const step = STEPS[event.key]
      if (!step && event.key !== 'Enter' && event.key !== 'Escape') return
      event.preventDefault()
      event.stopPropagation()
      if (!step) return done(event.key === 'Enter')
      setRect((now) => dragged(now, whole, event.shiftKey ? 'se' : 'move', step[0] * 4, step[1] * 4))
    }
    addEventListener('keydown', press, true)
    return () => removeEventListener('keydown', press, true)
  }, [])
  const at = ({ x, y, w, h }: Rect, from: Rect | null) => ({ left: (x - (from?.x ?? 0)) * lens.scale + (from ? 0 : lens.left), top: (y - (from?.y ?? 0)) * lens.scale + (from ? 0 : lens.top), width: w * lens.scale, height: h * lens.scale })
  const move = (event: PointerEvent) => {
    if (!held.current) return
    const angle = (-turned * Math.PI) / 180
    const [dx, dy] = [(event.clientX - held.current.x) / lens.scale, (event.clientY - held.current.y) / lens.scale]
    setRect(dragged(held.current.rect, whole, held.current.grip, dx * Math.cos(angle) - dy * Math.sin(angle), dx * Math.sin(angle) + dy * Math.cos(angle)))
  }
  const origin = `${(start.x + start.w / 2 - whole.x) * lens.scale}px ${(start.y + start.h / 2 - whole.y) * lens.scale}px`
  return (
    <div className="cropping" onMouseDown={(event) => event.preventDefault()} onPointerDown={(event) => (event.stopPropagation(), event.target === event.currentTarget && done(true))}>
      <div style={{ ...at(whole, null), transform: `rotate(${turned}deg)`, transformOrigin: origin }}>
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
      <div className="crop-bar" onPointerDown={(event) => event.stopPropagation()}>
        <p role="status">
          {say(['Drag the edges', 'Ziehe die Kanten'])}
          <span className="wide-only">{say([' or use the arrow keys, with Shift for the size', ' oder nimm die Pfeiltasten, mit Umschalt für die Größe'])}</span>
        </p>
        <button type="button" onClick={() => done(true)}>
          <Check size={16} aria-hidden /> {say(['Crop', 'Zuschneiden'])}
        </button>
        <button type="button" onClick={() => done(false)}>
          <X size={16} aria-hidden /> {say(['Cancel', 'Abbrechen'])}
        </button>
      </div>
    </div>
  )
}
