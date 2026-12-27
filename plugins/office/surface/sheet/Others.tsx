import { useEffect } from 'react'
import type { Near } from '../core/session.ts'
import { useStore } from '../core/store.ts'
import { toned } from '../ui/tones.ts'
import type { Ringed } from './draw/painter.ts'
import type { Model } from './model.ts'
import type { Stage } from './stage.ts'
import { useStageMoves } from './ThingFrame.tsx'
import type { Area, Frame } from './types.ts'

type Place = { sheet: number; ranges: readonly Area[]; frame: Frame }

const placeOf = ({ place }: Near): Place | null => place as Place | null

export function ringsOfOthers(others: readonly Near[], sheet: number): Ringed[] {
  return others.flatMap((one) => {
    const place = placeOf(one)
    if (place?.sheet !== sheet) return []
    return place.ranges.map((area) => ({ area, colour: one.tone, fill: `${one.tone}14`, width: 2 }))
  })
}

export function Others({ model, stage }: { model: Model; stage: Stage }) {
  const { session, state } = model
  const { others, toward } = useStore(session.near, (near) => near)
  const sheet = state.view.sheet
  useStageMoves(stage)
  useEffect(() => {
    const one = others.find(({ id }) => id === toward)
    const place = one && placeOf(one)
    if (!toward || !place) return
    if (place.sheet !== sheet) return void session.run('sheet.activate', { sheet: place.sheet })
    stage.reveal(place.frame)
    session.near.set({ toward: null })
  }, [toward, others, sheet])
  const [left = 0, top = 0] = stage.lens()?.heads ?? []
  return others.map((one) => {
    const place = placeOf(one)
    const at = place?.sheet === sheet ? stage.framed(place.frame) : null
    if (!at || at.left < left || at.top < top) return null
    return (
      <div key={one.id} className="other" style={toned(one.tone)}>
        <i className="stands" style={{ left: at.left, top: at.top, height: 0 }}>
          <span key={place?.frame.join()}>{one.name}</span>
        </i>
      </div>
    )
  })
}
