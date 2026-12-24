import { useEffect, useRef, type CSSProperties, type PointerEvent } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import type { Params } from '../../core/session.ts'
import type { Model } from '../model.ts'
import type { TabKind, TabStop } from '../session.ts'
import { useSlide, type Slide } from './slide.ts'
import { KINDS, Sign } from './Stop.tsx'
import { DEEP, drawTicks, POINTS_PER_CM, snapped } from './ticks.ts'

type Mark = 'left' | 'first' | 'right'
type Props = { model: Model; css: number; left: number; scrolled: number; readOnly: boolean; dark: boolean; kind: TabKind }

const NAMES: Record<Mark, Words> = { left: ['Left indent', 'Linker Einzug'], first: ['First line indent', 'Erstzeileneinzug'], right: ['Right indent', 'Rechter Einzug'] }
const LEAST_TEXT = 36

export const shownLength = (points: number): number => Math.round((points / POINTS_PER_CM) * 100) / 100

export function Ruler({ model, css, left, scrolled, readOnly, dark, kind }: Props) {
  const say = useWords()
  const canvas = useRef<HTMLCanvasElement>(null)
  const { slide, valueOf, away } = useSlide(css, false, readOnly)
  const { section, status, view } = model.state
  const paragraph = status.paragraph
  const page = section ? (view.pages[view.caret?.[0] ?? 0]?.[0] ?? section.pageW) : 0
  const width = page * css
  const marginLeft = valueOf('marginLeft', section?.marginLeft ?? 0)
  const marginRight = valueOf('marginRight', section?.marginRight ?? 0)
  const zero = marginLeft * css
  useEffect(() => {
    if (canvas.current) drawTicks(canvas.current, { length: width, css, zero })
  }, [width, css, zero, dark])
  if (!section || !paragraph) return <div className="ruler" />
  const send = (id: string, params: Params, words: Words) => model.run({ id, params, words })
  const values: Record<Mark, number> = { left: valueOf('left', paragraph.left), first: valueOf('first', paragraph.first), right: valueOf('right', paragraph.right) }
  const spots: Record<Mark, number> = { left: zero + values.left * css, first: zero + (values.left + values.first) * css, right: width - (marginRight + values.right) * css }
  const indents = (mark: Mark) => (value: number) => {
    const next = { left: paragraph.left, first: paragraph.first, right: paragraph.right }
    next[mark] = value
    send('para.indents', { left: next.left, right: next.right, firstLine: next.first }, ['Indents', 'Einzüge'])
  }
  const stops = (params: Params) => send('para.tabs', params, ['Tab stops', 'Tabstopps'])
  const add = (event: PointerEvent<HTMLElement>) => {
    const pos = snapped((event.clientX - event.currentTarget.getBoundingClientRect().left - zero) / css)
    if (!readOnly && event.button === 0 && pos > 0 && pos < page - marginLeft - marginRight) stops({ set: [{ pos, align: kind }] })
  }
  const slider = (name: Words, wanted: Slide, className: string, style: CSSProperties) => (
    <button key={wanted.key} type="button" className={className} role="slider" aria-label={say(name)} aria-valuenow={shownLength(valueOf(wanted.key, wanted.value))} title={say(name)} style={style} {...slide(wanted)} />
  )
  const margin = (key: 'marginLeft' | 'marginRight', side: 'left' | 'right', words: Words, other: number, style: CSSProperties) =>
    slider(words, { key, value: section[key], sign: side === 'left' ? 1 : -1, least: 0, most: page - other - LEAST_TEXT, done: (value) => send('layout.margins', { [side]: value }, ['Margins', 'Seitenränder']) }, 'edge', style)
  const stop = (tab: TabStop, index: number) => {
    const key = `tab${index}`
    const words = KINDS.find(([one]) => one === tab.align)?.[1] ?? ['', '']
    const name: Words = [`Tab stop, ${words[0]}`, `Tabstopp, ${words[1]}`]
    const wanted: Slide = { key, value: tab.pos, least: 0, most: page, done: (pos) => stops({ clear: [tab.pos], set: [{ ...tab, pos }] }), away: () => stops({ clear: [tab.pos] }) }
    return (
      <button key={key} type="button" className={away === key ? 'stop away' : 'stop'} role="slider" aria-label={say(name)} aria-valuenow={shownLength(valueOf(key, tab.pos))} title={say(name)} style={{ left: zero + valueOf(key, tab.pos) * css }} onDoubleClick={() => send('ui.tabs', {}, ['Tab stops', 'Tabstopps'])} {...slide(wanted)}>
        <Sign kind={tab.align} />
      </button>
    )
  }
  return (
    <div className="ruler">
      <div style={{ left: left - scrolled, width }} onPointerDown={add}>
        <i className="out" style={{ left: 0, width: zero }} />
        <i className="out" style={{ right: 0, width: marginRight * css }} />
        <canvas ref={canvas} style={{ width, height: DEEP }} aria-hidden />
        {margin('marginLeft', 'left', ['Left margin', 'Linker Seitenrand'], section.marginRight, { left: zero - 6 })}
        {margin('marginRight', 'right', ['Right margin', 'Rechter Seitenrand'], section.marginLeft, { left: width - marginRight * css })}
        {paragraph.tabs.map(stop)}
        {(Object.keys(NAMES) as Mark[]).map((mark) => slider(NAMES[mark], { key: mark, value: paragraph[mark], sign: mark === 'right' ? -1 : 1, done: indents(mark) }, `mark ${mark}`, { left: spots[mark] }))}
      </div>
    </div>
  )
}
