import type { PointerEvent } from 'react'
import { useWords } from '../core/words.ts'
import { shownX, shownY } from './draw/lens.ts'
import type { Model } from './model.ts'
import type { Pointer } from './pointer.ts'
import type { Stage } from './stage.ts'
import { useStageMoves } from './ThingFrame.tsx'
import type { Area } from './types.ts'

const SIZE = 9
const BESIDE_THE_FILL_MARK = 6

function cornerOf(stage: Stage, area: Area): readonly [left: number, top: number] | null {
  const lens = stage.lens()
  const frame = stage.areaFrame([area[2], area[3], area[2], area[3]])
  if (!lens || !frame) return null
  const { frozen } = lens.window
  const [right, bottom] = [frame[0] + frame[2], frame[1] + frame[3]]
  const at = [shownX(lens, frame[0]) + frame[2] * lens.zoom, shownY(lens, frame[1]) + frame[3] * lens.zoom] as const
  const least = [lens.heads[0] + (right > frozen[1] ? frozen[1] * lens.zoom : 0) + SIZE, lens.heads[1] + (bottom > frozen[0] ? frozen[0] * lens.zoom : 0) + SIZE] as const
  return at[0] < least[0] || at[1] < least[1] || at[0] > lens.size[0] || at[1] > lens.size[1] ? null : at
}

export function TableGrip({ stage, model, pointer }: { stage: Stage; model: Model; pointer: Pointer }) {
  const say = useWords()
  const { state, editing } = model
  useStageMoves(stage)
  const { table } = state.status
  const at = table && !editing.now && !state.chosen && cornerOf(stage, table.range)
  if (!table || !at) return null
  const chosen = state.view.ranges.at(-1)
  const beside = chosen?.[2] === table.range[2] && chosen[3] === table.range[3] ? BESIDE_THE_FILL_MARK : 0
  const start = (event: PointerEvent) => {
    event.preventDefault()
    event.currentTarget.setPointerCapture(event.pointerId)
    pointer.grow(table)
  }
  return <i className="table-grip" title={say(['Resize table', 'Tabellengröße ändern'])} style={{ left: at[0] - SIZE - beside, top: at[1] - SIZE - beside }} onPointerDown={start} onPointerMove={pointer.move} onPointerUp={pointer.up} onPointerCancel={pointer.cancel} />
}
