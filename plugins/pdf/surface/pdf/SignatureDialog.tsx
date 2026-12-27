import { useRef, useState, type PointerEvent } from 'react'
import { useWords } from '../core/words.ts'
import { Dialog } from '../ui/Dialog.tsx'
import { takeTool, useHost, type Signature } from './host.ts'
import type { Point } from './model.ts'
import { pathOf } from './Sheet.tsx'
import { textOf } from './signature.ts'
import { signIn } from './signing.ts'

const WIDE = 420
const HIGH = 160

export function SignaturePicture({ signature }: { signature: Exclude<Signature, null> }) {
  if ('text' in signature) return <i className="typed-signature">{signature.text}</i>
  return (
    <svg viewBox={`-4 -4 ${signature.wide + 8} ${signature.high + 8}`} aria-hidden>
      <path d={signature.strokes.map(pathOf).join('')} fill="none" stroke="currentColor" strokeWidth={3} strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  )
}

function trimmed(strokes: readonly (readonly Point[])[]): Signature {
  const points = strokes.flat()
  const [xs, ys] = [points.map(([x]) => x), points.map(([, y]) => y)]
  const [left, top] = [Math.min(...xs), Math.min(...ys)]
  return { strokes: strokes.map((stroke) => stroke.map(([x, y]) => [x - left, y - top])), wide: Math.max(8, Math.max(...xs) - left), high: Math.max(8, Math.max(...ys) - top) }
}

export function SignatureDialog() {
  const host = useHost()
  const say = useWords()
  const [way, setWay] = useState<'draw' | 'type'>('draw')
  const [strokes, setStrokes] = useState<Point[][]>([])
  const [text, setText] = useState(host.file.person)
  const [keeping, setKeeping] = useState(true)
  const drawing = useRef(false)
  const at = (event: PointerEvent<SVGSVGElement>): Point => {
    const box = event.currentTarget.getBoundingClientRect()
    return [((event.clientX - box.left) / box.width) * WIDE, ((event.clientY - box.top) / box.height) * HIGH]
  }
  const close = () => host.frame.set({ dialog: null, signing: null })
  const keep = () => {
    const signature = way === 'type' ? (text.trim() ? { text: text.trim() } : null) : strokes.some((stroke) => stroke.length > 1) ? trimmed(strokes) : null
    if (!signature) return
    const { signing, panel } = host.frame.get()
    host.frame.set({ signature, dialog: null, panel: signing ? panel : 'sign' })
    if (keeping) host.surface.send('signature', textOf(signature))
    if (signing) return void signIn(host, signing)
    takeTool(host, 'sign')
  }
  return (
    <Dialog
      words={['Your signature', 'Deine Unterschrift']}
      submit={['Use it', 'Verwenden']}
      onClose={close}
      onSubmit={keep}
      more={
        way === 'draw' && strokes.length > 0 ? (
          <button type="button" className="ac-button" onClick={() => setStrokes([])}>
            {say(['Clear', 'Leeren'])}
          </button>
        ) : null
      }
    >
      <div className="segments" role="radiogroup" aria-label={say(['Kind', 'Art'])}>
        {(['draw', 'type'] as const).map((kind) => (
          <button key={kind} type="button" role="radio" aria-checked={way === kind} onClick={() => setWay(kind)}>
            {kind === 'draw' ? say(['Draw', 'Zeichnen']) : say(['Type', 'Tippen'])}
          </button>
        ))}
      </div>
      {way === 'type' ? (
        <label className="whole">
          <span>{say(['Your name', 'Dein Name'])}</span>
          <input className="ac-field" value={text} onChange={(event) => setText(event.currentTarget.value)} />
        </label>
      ) : (
        <svg
          className="pad"
          viewBox={`0 0 ${WIDE} ${HIGH}`}
          role="img"
          aria-label={say(['Draw your signature here', 'Zeichne hier deine Unterschrift'])}
          onPointerDown={(event) => {
            drawing.current = true
            event.currentTarget.setPointerCapture(event.pointerId)
            const start = at(event)
            setStrokes((held) => [...held, [start]])
          }}
          onPointerMove={(event) => {
            if (!drawing.current) return
            const next = at(event)
            setStrokes((held) => [...held.slice(0, -1), [...(held.at(-1) ?? []), next]])
          }}
          onPointerUp={() => (drawing.current = false)}
        >
          <line x1="24" x2={WIDE - 24} y1={HIGH - 36} y2={HIGH - 36} stroke="var(--border)" />
          <path d={strokes.map(pathOf).join('')} fill="none" stroke="currentColor" strokeWidth={3} strokeLinecap="round" strokeLinejoin="round" />
        </svg>
      )}
      <label className="whole tick">
        <input type="checkbox" className="ac-checkbox" checked={keeping} onChange={(event) => setKeeping(event.currentTarget.checked)} />
        <span>{say(['Keep it for my next files. Only I can see it.', 'Für meine nächsten Dateien merken. Nur ich sehe sie.'])}</span>
      </label>
    </Dialog>
  )
}
