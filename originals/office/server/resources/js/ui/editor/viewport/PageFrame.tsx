import type { ReactNode } from 'react'
import { cn } from '@/ui/shadcn/utils'
import { RemoteCaret, RemoteSelection } from '../collab/RemoteOverlay'
import type { CaretBox, SelectionBox } from '../engine/types'
import { stripKey, stripsFor, type Slot } from './layout'
import type { RemoteMark } from './types'
import { canvasSurface, type TilePainter } from './TilePainter'
import type { ScrollBox } from '@/ui/hooks/useScrollBox'

type Props = {
  slot: Slot
  css: number
  scale: number
  box: ScrollBox
  painter: TilePainter
  caret: CaretBox | null
  selection: readonly SelectionBox[]
  remotes: readonly RemoteMark[]
  readOnly: boolean
  children?: ReactNode
}

const MARGIN_PX = 240

function toBox(box: SelectionBox, css: number) {
  return { x: box.x * css, y: box.y * css, width: box.w * css, height: box.h * css }
}

export function PageFrame({ slot, css, scale, box, painter, caret, selection, remotes, readOnly, children }: Props) {
  const strips = stripsFor(slot, css, box.top, box.height, MARGIN_PX)
  const width = slot.width / css
  return (
    <div data-page-frame={slot.index} data-testid="engine-page" className="absolute bg-white shadow-xs ring-1 ring-border" style={{ left: slot.left, top: slot.top, width: slot.width, height: slot.height }}>
      {strips.map((strip) => {
        const key = `${strip.page}:${strip.index}`
        const job = { page: strip.page, y: strip.y, w: width, h: strip.h, scale }
        return (
          <canvas
            key={stripKey(strip)}
            data-strip={key}
            aria-hidden
            className="absolute left-0 block"
            style={{ top: strip.y * css, width: slot.width, height: strip.h * css }}
            ref={(canvas) => (canvas ? painter.attach(key, job, canvasSurface(canvas)) : undefined)}
          />
        )
      })}
      {selection.map((rect, index) => (
        <div key={index} data-testid="engine-selection" className="pointer-events-none absolute bg-primary/25" style={{ left: rect.x * css, top: rect.y * css, width: rect.w * css, height: rect.h * css }} />
      ))}
      {remotes.map((mark) => (
        <div key={mark.connection} className="pointer-events-none absolute inset-0">
          <RemoteSelection view={{ connection: mark.connection, name: mark.name, color: mark.color, caret: null, selection: mark.selection.filter((rect) => rect.page === slot.index).map((rect) => toBox(rect, css)) }} />
          {mark.caret && mark.caret.page === slot.index ? (
            <RemoteCaret view={{ connection: mark.connection, name: mark.name, color: mark.color, caret: { x: mark.caret.x * css, y: mark.caret.top * css, width: 1, height: mark.caret.height * css }, selection: [] }} />
          ) : null}
        </div>
      ))}
      {children}
      {caret ? (
        <div data-testid="engine-caret" className={cn('pointer-events-none absolute bg-black', readOnly && 'hidden')} style={{ left: caret.x * css, top: caret.top * css, height: caret.height * css, width: Math.max(1.5, caret.width * css) }} />
      ) : null}
    </div>
  )
}
