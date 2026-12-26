import { useEffect, useRef } from 'react'
import { useWords } from '../core/words.ts'
import type { Lens } from './lens.ts'
import type { Model } from './model.ts'

const CM = 72 / 2.54
const THICK = 18

function drawn(canvas: HTMLCanvasElement, down: boolean, from: number, scale: number, length: number, middle: number): void {
  const box = canvas.getBoundingClientRect()
  const ratio = devicePixelRatio
  canvas.width = box.width * ratio
  canvas.height = box.height * ratio
  const pen = canvas.getContext('2d')
  if (!pen) return
  const style = getComputedStyle(canvas)
  pen.scale(ratio, ratio)
  pen.fillStyle = style.backgroundColor
  if (down) pen.fillRect(0, from, THICK, length * scale)
  else pen.fillRect(from, 0, length * scale, THICK)
  pen.fillStyle = style.color
  pen.font = '9px Inter, sans-serif'
  pen.textAlign = 'center'
  pen.textBaseline = 'middle'
  const every = CM * scale < 18 ? 5 : 1
  const most = Math.floor(length / 2 / CM)
  for (let at = -most; at <= most; at += 1) {
    const place = from + (middle + at * CM) * scale
    const named = at % every === 0
    const half = place + (CM * scale) / 2
    if (named && down) {
      pen.save()
      pen.translate(THICK / 2, place)
      pen.rotate(-Math.PI / 2)
      pen.fillText(String(Math.abs(at)), 0, 0)
      pen.restore()
    } else if (named) pen.fillText(String(Math.abs(at)), place, THICK / 2)
    if (every === 1 && at < most) pen.fillRect(down ? 6 : half, down ? half : 6, down ? 6 : 1, down ? 1 : 6)
  }
}

function Marks({ model, scale, from }: { model: Model; scale: number; from: number }) {
  const say = useWords()
  const { session, state } = model
  const { ruler } = state.status
  if (!ruler || ruler.rotated || model.readOnly) return null
  const mark = (kind: 'first' | 'left', at: number, words: readonly [string, string], change: (pt: number) => Record<string, number>) => (
    <button
      type="button"
      className={`mark ${kind}`}
      style={{ left: from + (ruler.x + at) * scale }}
      title={say(words)}
      aria-label={say(words)}
      onPointerDown={(event) => event.currentTarget.setPointerCapture(event.pointerId)}
      onPointerUp={(event) => {
        const box = event.currentTarget.parentElement?.getBoundingClientRect()
        if (box) void session.run('format.paragraph', change(Math.max(0, Math.round((event.clientX - box.left - from) / scale - ruler.x))))
      }}
      onKeyDown={(event) => {
        const by = { ArrowLeft: -6, ArrowRight: 6 }[event.key]
        if (by) void session.run('format.paragraph', change(Math.max(0, at + by)))
      }}
    />
  )
  return (
    <>
      {mark('first', ruler.marginLeft + ruler.indent, ['First line indent', 'Erstzeileneinzug'], (pt) => ({ indentFirst: pt - ruler.marginLeft }))}
      {mark('left', ruler.marginLeft, ['Left indent', 'Linker Einzug'], (pt) => ({ indentLeft: pt }))}
    </>
  )
}

export function Rulers({ model, lens, x, y }: { model: Model; lens: Lens; x: number; y: number }) {
  const [width, height] = model.state.view.size
  const across = useRef<HTMLCanvasElement>(null)
  const downwards = useRef<HTMLCanvasElement>(null)
  useEffect(() => {
    if (across.current) drawn(across.current, false, lens.left - x, lens.scale, width, width / 2)
    if (downwards.current) drawn(downwards.current, true, lens.top - y, lens.scale, height, height / 2)
  }, [lens, x, y, width, height, model.dark])
  return (
    <>
      <div className="ruler across">
        <canvas ref={across} aria-hidden />
        <Marks model={model} scale={lens.scale} from={lens.left - x} />
      </div>
      <div className="ruler downwards" aria-hidden>
        <canvas ref={downwards} />
      </div>
    </>
  )
}
