import { useEffect } from 'react'
import type { Near } from '../core/session.ts'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { toned } from '../ui/tones.ts'
import { onScreen, type Lens } from './lens.ts'
import type { Model } from './model.ts'
import type { Point, Quad } from './types.ts'

type Place = { slide: number; frames: readonly Quad[]; marked: readonly Quad[]; caret: readonly [Point, Point] | null }

const placeOf = ({ place }: Near): Place | null => place as Place | null

const highest = (points: readonly Point[]): Point | null => points.reduce<Point | null>((best, point) => (!best || point[1] < best[1] || (point[1] === best[1] && point[0] < best[0]) ? point : best), null)

function Other({ one, place, lens }: { one: Near; place: Place; lens: Lens }) {
  const put = (points: Quad) => points.map((point) => onScreen(lens, point).map((value) => value.toFixed(1)).join()).join(' ')
  const [head, foot] = (place.caret ?? []).map((point) => onScreen(lens, point))
  const spot = head ?? highest(place.frames.flat().map((point) => onScreen(lens, point)))
  if (!spot) return null
  return (
    <div className="other" style={toned(one.tone)}>
      <svg className="drawn" width={lens.width} height={lens.height} aria-hidden>
        {place.marked.map((quad, index) => <polygon key={index} className="kept" points={put(quad)} />)}
        {place.frames.map((quad, index) => <polygon key={index} points={put(quad)} />)}
      </svg>
      <i className="stands" style={{ left: spot[0], top: spot[1], height: foot ? foot[1] - spot[1] : 0 }}>
        <span key={`${place.slide}:${place.frames.join()}`}>{one.name}</span>
      </i>
    </div>
  )
}

export function Others({ model, lens }: { model: Model; lens: Lens }) {
  const { session, state } = model
  const { others, toward } = useStore(session.near, (near) => near)
  const { slide } = state.view
  useEffect(() => {
    const one = others.find(({ id }) => id === toward)
    const place = one && placeOf(one)
    if (!toward || !place) return
    session.near.set({ toward: null })
    if (place.slide !== slide) void session.run('slide.go', { index: place.slide })
  }, [toward, others, slide])
  return others.map((one) => {
    const place = placeOf(one)
    return place?.slide === slide ? <Other key={one.id} one={one} place={place} lens={lens} /> : null
  })
}

export function Seen({ others, slide }: { others: readonly Near[]; slide: number }) {
  const say = useWords()
  const here = others.filter((one) => placeOf(one)?.slide === slide)
  if (!here.length) return null
  const names = here.map(({ name }) => name).join(', ')
  return (
    <span className="seen" role="img" title={names} aria-label={say([`Here: ${names}`, `Hier: ${names}`])}>
      {here.slice(0, 4).map(({ id, tone }) => <i key={id} style={toned(tone)} />)}
    </span>
  )
}
