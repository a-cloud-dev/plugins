import { useEffect, useRef } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import type { Model } from '../model.ts'
import type { Placed } from '../places.ts'
import type { TabKind } from '../session.ts'
import { shownLength } from './Ruler.tsx'
import { useSlide } from './slide.ts'
import { KINDS, Sign } from './Stop.tsx'
import { DEEP, drawTicks } from './ticks.ts'

const LEAST_TEXT = 36
const SIDES = [
  ['marginTop', 'top', ['Top margin', 'Oberer Seitenrand']],
  ['marginBottom', 'bottom', ['Bottom margin', 'Unterer Seitenrand']],
] as const satisfies readonly (readonly ['marginTop' | 'marginBottom', string, Words])[]

export function Corner({ kind, onKind }: { kind: TabKind; onKind: (kind: TabKind) => void }) {
  const say = useWords()
  const at = KINDS.findIndex(([one]) => one === kind)
  const words = KINDS[at]?.[1] ?? ['', '']
  const name: Words = [`New tab stops: ${words[0]}`, `Neue Tabstopps: ${words[1]}`]
  return (
    <button type="button" className="corner" title={say(name)} aria-label={say(name)} onClick={() => onKind(KINDS[(at + 1) % KINDS.length]?.[0] ?? 'left')}>
      <Sign kind={kind} />
    </button>
  )
}

export function SideRuler({ model, css, at, scrolled, readOnly, dark }: { model: Model; css: number; at: Placed | undefined; scrolled: number; readOnly: boolean; dark: boolean }) {
  const say = useWords()
  const canvas = useRef<HTMLCanvasElement>(null)
  const { slide, valueOf } = useSlide(css, true, readOnly)
  const { section } = model.state
  const height = at?.height ?? 0
  const top = valueOf('marginTop', section?.marginTop ?? 0) * css
  const bottom = valueOf('marginBottom', section?.marginBottom ?? 0) * css
  useEffect(() => {
    if (canvas.current) drawTicks(canvas.current, { length: height, css, zero: top, downwards: true })
  }, [height, css, top, dark])
  if (!section || !at) return <div className="ruler side" />
  return (
    <div className="ruler side">
      <div style={{ top: at.top - scrolled, height }}>
        <i className="out" style={{ top: 0, height: top }} />
        <i className="out" style={{ bottom: 0, top: 'auto', height: bottom }} />
        <canvas ref={canvas} style={{ width: DEEP, height }} aria-hidden />
        {SIDES.map(([key, side, words]) => (
          <button
            key={key}
            type="button"
            className="edge"
            role="slider"
            aria-orientation="vertical"
            aria-label={say(words)}
            aria-valuenow={shownLength(valueOf(key, section[key]))}
            title={say(words)}
            style={{ top: side === 'top' ? top - 6 : height - bottom }}
            {...slide({ key, value: section[key], sign: side === 'top' ? 1 : -1, least: 0, most: height / css - section[side === 'top' ? 'marginBottom' : 'marginTop'] - LEAST_TEXT, done: (value) => model.run({ id: 'layout.margins', params: { [side]: value }, words: ['Margins', 'Seitenränder'] }) })}
          />
        ))}
      </div>
    </div>
  )
}
