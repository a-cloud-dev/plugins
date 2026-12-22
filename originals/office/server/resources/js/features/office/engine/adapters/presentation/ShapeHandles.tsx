import { useState, type PointerEvent } from 'react'
import { RotateCwIcon } from 'lucide-react'
import { useT } from '@/i18n'
import { ToolbarButton } from '@/ui/kit'
import { HANDLES, handlePoint, resizedBox, round, type Box, type Handle } from './resizeModel'
import type { DeckShape } from './types'

type Props = { shape: DeckShape; scale: number; onResize: (box: Box) => void; onRotate: () => void }

type Active = { handle: Handle; x: number; y: number; box: Box }

const CURSORS: Record<Handle, string> = {
  nw: 'cursor-nwse-resize',
  se: 'cursor-nwse-resize',
  ne: 'cursor-nesw-resize',
  sw: 'cursor-nesw-resize',
  n: 'cursor-ns-resize',
  s: 'cursor-ns-resize',
  e: 'cursor-ew-resize',
  w: 'cursor-ew-resize',
}

export function ShapeHandles({ shape, scale, onResize, onRotate }: Props) {
  const t = useT()
  const [active, setActive] = useState<Active | null>(null)
  const start: Box = { x: shape.x, y: shape.y, w: shape.w, h: shape.h }
  const box = active?.box ?? start
  const begin = (handle: Handle, event: PointerEvent) => {
    event.stopPropagation()
    event.currentTarget.setPointerCapture(event.pointerId)
    setActive({ handle, x: event.clientX, y: event.clientY, box: start })
  }
  const move = (event: PointerEvent) => {
    if (!active) return
    const delta = { x: (event.clientX - active.x) / scale, y: (event.clientY - active.y) / scale }
    setActive({ ...active, box: resizedBox(start, active.handle, delta, event.shiftKey || active.handle.length === 2) })
  }
  const end = () => {
    if (active && (active.box.w !== start.w || active.box.h !== start.h || active.box.x !== start.x || active.box.y !== start.y)) {
      onResize({ x: round(active.box.x), y: round(active.box.y), w: round(active.box.w), h: round(active.box.h) })
    }
    setActive(null)
  }
  return (
    <div data-testid="shape-handles" className="pointer-events-none absolute" style={{ left: box.x * scale, top: box.y * scale, width: box.w * scale, height: box.h * scale }}>
      {active ? <div className="absolute inset-0 border-2 border-primary" /> : null}
      {HANDLES.map((handle) => {
        const at = handlePoint({ x: 0, y: 0, w: box.w * scale, h: box.h * scale }, handle)
        return (
          <div
            key={handle}
            data-testid={`handle-${handle}`}
            className={`pointer-events-auto absolute size-2 -translate-x-1/2 -translate-y-1/2 rounded-sm border border-primary bg-background ${CURSORS[handle]}`}
            style={{ left: at.x, top: at.y }}
            onPointerDown={(event) => begin(handle, event)}
            onPointerMove={move}
            onPointerUp={end}
          />
        )
      })}
      <div className="pointer-events-auto absolute left-1/2 -translate-x-1/2 -translate-y-full pb-1" style={{ top: -4 }} onPointerDown={(event) => event.stopPropagation()}>
        <ToolbarButton label={t('office.deck.rotate')} icon={<RotateCwIcon className="size-4" />} onClick={onRotate} />
      </div>
    </div>
  )
}
