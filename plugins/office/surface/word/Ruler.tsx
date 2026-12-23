import { useEffect, useRef, useState, type PointerEvent } from 'react'
import { useWords, type Words } from '../core/words.ts'
import type { Model } from './model.ts'

const POINTS_PER_CM = 72 / 2.54
const SNAP = POINTS_PER_CM / 4

type Mark = 'left' | 'first' | 'right'
type Props = { model: Model; css: number; left: number; scrolled: number; readOnly: boolean }

const NAMES: Record<Mark, Words> = { left: ['Left indent', 'Linker Einzug'], first: ['First line indent', 'Erstzeileneinzug'], right: ['Right indent', 'Rechter Einzug'] }

function drawTicks(canvas: HTMLCanvasElement, width: number, css: number, zero: number, colour: string): void {
  canvas.width = Math.round(width * devicePixelRatio)
  canvas.height = Math.round(18 * devicePixelRatio)
  const pen = canvas.getContext('2d')
  if (!pen) return
  pen.scale(devicePixelRatio, devicePixelRatio)
  pen.fillStyle = colour
  pen.font = '9px Inter, system-ui, sans-serif'
  pen.textAlign = 'center'
  const quarter = (POINTS_PER_CM / 4) * css
  for (let step = Math.ceil(-zero / quarter); zero + step * quarter < width; step += 1) {
    const x = zero + step * quarter
    if (step % 4 === 0) step === 0 ? undefined : pen.fillText(String(Math.abs(step / 4)), x, 12)
    else pen.fillRect(Math.round(x), step % 2 === 0 ? 6 : 8, 1, step % 2 === 0 ? 6 : 2)
  }
}

export function Ruler({ model, css, left, scrolled, readOnly }: Props) {
  const say = useWords()
  const canvas = useRef<HTMLCanvasElement>(null)
  const { section, status, view } = model.state
  const paragraph = status.paragraph
  const page = section ? view.pages[view.caret?.[0] ?? 0]?.[0] ?? section.pageW : 0
  const width = page * css
  const zero = (section?.marginLeft ?? 0) * css
  const [dragged, setDragged] = useState<{ mark: Mark; value: number } | null>(null)
  const from = useRef({ x: 0, value: 0 })
  useEffect(() => {
    if (canvas.current) drawTicks(canvas.current, width, css, zero, getComputedStyle(canvas.current).color)
  }, [width, css, zero])
  if (!section || !paragraph) return <div className="ruler" />
  const values: Record<Mark, number> = { left: paragraph.left, first: paragraph.first, right: paragraph.right }
  if (dragged) values[dragged.mark] = dragged.value
  const spots: Record<Mark, number> = { left: zero + values.left * css, first: zero + (values.left + values.first) * css, right: width - (section.marginRight + values.right) * css }
  const down = (mark: Mark) => (event: PointerEvent) => {
    if (readOnly) return
    event.currentTarget.setPointerCapture(event.pointerId)
    from.current = { x: event.clientX, value: values[mark] }
    setDragged({ mark, value: values[mark] })
  }
  const move = (event: PointerEvent) => {
    if (!dragged) return
    const by = ((event.clientX - from.current.x) / css) * (dragged.mark === 'right' ? -1 : 1)
    setDragged({ ...dragged, value: Math.round((from.current.value + by) / SNAP) * SNAP })
  }
  const send = (next: Record<Mark, number>) => model.run({ id: 'para.indents', params: { left: next.left, right: next.right, firstLine: next.first }, words: ['Indents', 'Einzüge'] })
  const up = () => {
    if (dragged) send(values)
    setDragged(null)
  }
  return (
    <div className="ruler">
      <div style={{ left: left - scrolled, width }}>
        <i className="out" style={{ left: 0, width: zero }} />
        <i className="out" style={{ right: 0, width: section.marginRight * css }} />
        <canvas ref={canvas} style={{ width, height: 18 }} aria-hidden />
        {(Object.keys(NAMES) as Mark[]).map((mark) => (
          <button
            key={mark}
            type="button"
            className={`mark ${mark}`}
            role="slider"
            aria-label={say(NAMES[mark])}
            aria-valuenow={Math.round((values[mark] / POINTS_PER_CM) * 100) / 100}
            title={say(NAMES[mark])}
            style={{ left: spots[mark] }}
            onPointerDown={down(mark)}
            onPointerMove={move}
            onPointerUp={up}
            onKeyDown={(event) => {
              const by = { ArrowRight: SNAP, ArrowLeft: -SNAP }[event.key]
              if (!by || readOnly) return
              event.preventDefault()
              send({ ...values, [mark]: values[mark] + (mark === 'right' ? -by : by) })
            }}
          />
        ))}
      </div>
    </div>
  )
}
