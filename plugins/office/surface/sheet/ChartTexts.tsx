import { type CSSProperties, type KeyboardEvent, useLayoutEffect, useRef, useState } from 'react'
import { useWords, type Words } from '../core/words.ts'
import type { Model } from './model.ts'
import type { Stage } from './stage.ts'
import { useStageMoves } from './ThingFrame.tsx'
import type { Frame, Prim, Thing } from './types.ts'

type Text = Extract<Prim, { Text: object }>['Text']
type Name = 'title' | 'xTitle' | 'yTitle'

const NAMES: Readonly<Record<Name, Words>> = {
  title: ['Chart title', 'Diagrammtitel'],
  xTitle: ['Horizontal axis title', 'Titel der horizontalen Achse'],
  yTitle: ['Vertical axis title', 'Titel der vertikalen Achse'],
}
const SHIFTS: Readonly<Record<string, number>> = { Top: 0.5, Middle: 0, Bottom: -0.5 }

const shift = ({ valign }: Text): number => SHIFTS[valign] ?? 0

function found(prims: readonly Prim[], wanted: string, upright: boolean): Text | null {
  for (const prim of prims) {
    if ('Text' in prim && prim.Text.text === wanted && (prim.Text.rotation === 0) !== upright) return prim.Text
  }
  return null
}

function shownPart({ frame: [left, top] }: Thing, { x, y, text, size, rotation }: Text): Frame {
  const half = (text.length * size * 0.62) / 2 + 12
  const [wide, high] = rotation ? [size, half] : [half, size]
  return [left + x - wide, top + y - high, 2 * wide, 2 * high]
}

function placed(stage: Stage, thing: Thing, text: Text): CSSProperties | null {
  const at = stage.framed(thing.frame)
  if (!at) return null
  const { zoom } = stage
  const high = text.size * 1.5
  const long = Math.min(text.rotation ? thing.frame[3] : thing.frame[2], Math.max(80, text.text.length * text.size * 0.62 + 16))
  const [x, y] = text.rotation ? [text.x + shift(text) * high, text.y] : [text.x, text.y + shift(text) * high]
  return { left: at.left + (x - long / 2) * zoom, top: at.top + (y - high / 2) * zoom, width: long * zoom, height: high * zoom, fontSize: text.size * zoom, fontWeight: text.bold ? 600 : 400, transform: text.rotation ? `rotate(${text.rotation}rad)` : undefined }
}

function Writing({ name, value, style, onDone }: { name: Name; value: string; style: CSSProperties; onDone: (text: string | null, focus: boolean) => void }) {
  const say = useWords()
  const [text, setText] = useState(value)
  const field = useRef<HTMLInputElement>(null)
  useLayoutEffect(() => {
    field.current?.focus({ preventScroll: true })
    field.current?.select()
  }, [])
  const press = (event: KeyboardEvent) => {
    event.stopPropagation()
    if (event.nativeEvent.isComposing) return
    if (event.key !== 'Enter' && event.key !== 'Escape') return
    event.preventDefault()
    onDone(event.key === 'Enter' ? text : null, true)
  }
  return <input ref={field} className="chart-text" style={style} value={text} aria-label={say(NAMES[name])} onChange={(event) => setText(event.currentTarget.value)} onKeyDown={press} onBlur={() => onDone(text, false)} />
}

export function ChartTexts({ model, stage, thing }: { model: Model; stage: Stage; thing: Thing }) {
  const say = useWords()
  const { session, state, focus } = model
  const [open, setOpen] = useState<Name | null>(null)
  useStageMoves(stage)
  const { sheet, revision } = state.view
  const prims = stage.drawings.chart(sheet, thing, revision) ?? []
  const written: Readonly<Record<Name, string | null>> = { title: thing.title, xTitle: thing.chart?.x ?? null, yTitle: thing.chart?.y ?? null }
  const done = (name: Name, value: string) => (text: string | null, back: boolean) => {
    if (open !== name) return
    setOpen(null)
    if (text !== null && text !== value) void session.run('chart.set', { chart: thing.id, [name]: text })
    if (back) focus()
  }
  return (Object.keys(NAMES) as Name[]).map((name) => {
    const value = written[name]
    const text = value && found(prims, value, name === 'yTitle')
    const style = text && placed(stage, thing, text)
    if (!value || !style) return null
    if (open === name) return <Writing key={name} name={name} value={value} style={style} onDone={done(name, value)} />
    return <button key={name} type="button" className="chart-text" style={style} title={say(NAMES[name])} aria-label={`${say(NAMES[name])}: ${value}`} onClick={() => (stage.reveal(shownPart(thing, text)), setOpen(name))} />
  })
}
