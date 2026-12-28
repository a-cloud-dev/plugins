import { Move, MoveHorizontal, MoveVertical, Plus } from 'lucide-react'
import type { CSSProperties, PointerEvent } from 'react'
import type { Kind, Knob } from './grips.ts'
import type { Marks as Shown } from './useTables.ts'
import type { Box } from '../session.ts'

type Styled = (box: Box) => CSSProperties | null | undefined
type Props = { marks: Shown; styled: Styled; onHold: (event: PointerEvent, knob: Knob) => void }

const KNOBS: Partial<Record<Kind, typeof Plus>> = { whole: Move, column: MoveHorizontal, row: MoveVertical, addRow: Plus, addColumn: Plus }

export function Marks({ marks: { page, stroke, plus, corner, knobs }, styled, onHold }: Props) {
  const line = stroke && styled([page, stroke.x, stroke.y, stroke.width, stroke.height])
  const button = plus && styled([page, plus.x, plus.y, 0, 0])
  const mark = corner && styled([page, corner[0], corner[1], corner[2], corner[3]])
  const shape = stroke?.width && stroke.height ? ' box' : stroke?.height ? ' down' : ''
  return (
    <>
      {line ? <i className={`table-line${shape}${plus ? ' adds' : ''}`} style={line} /> : null}
      {mark ? <i className="table-corner" style={mark}><Move size={10} /></i> : null}
      {button ? <i className="table-plus" style={{ left: button.left, top: button.top }}><Plus size={12} strokeWidth={2.5} /></i> : null}
      {knobs.map((knob) => {
        const [kind, at] = [knob.grip[4], styled([page, knob.x, knob.y, 0, 0])]
        const Sign = KNOBS[kind]
        return at && Sign ? <i key={kind} className={`table-knob ${kind}`} style={{ left: at.left, top: at.top }} onPointerDown={(event) => onHold(event, knob)}><Sign size={14} /></i> : null
      })}
    </>
  )
}
