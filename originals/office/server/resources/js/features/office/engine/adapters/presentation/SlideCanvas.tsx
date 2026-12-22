import { useReducer, useRef, useState, type KeyboardEvent, type MouseEvent, type PointerEvent } from 'react'
import { useT } from '@/i18n'
import { useScrollBox } from '@/ui/hooks/useScrollBox'
import { PlainTextarea } from '@/ui/Fields'
import { cn } from '@/ui/cn'
import type { AdapterContext } from '@/ui/editor/adapter'
import { runCommand } from '@/ui/editor/model/run'
import { DRAW_TEXT, rectFrom } from './drawModel'
import { ShapeHandles } from './ShapeHandles'
import { SlideImage } from './SlideImage'
import { dragDelta, fitScale, moved, nudge, selectionParams, shapeAt, toSlide } from './model'
import { resizable } from './resizeModel'
import { useDeckView } from './useDeckView'
import type { DeckShape, Point } from './types'

type Drag = { shape: DeckShape; from: Point; now: Point } | null

function reduceDrag(_: Drag, next: Drag): Drag {
  return next
}

export function SlideCanvas({ session, readOnly, viewport, panel, setPanel }: AdapterContext) {
  const t = useT()
  const view = useDeckView(session)
  const frame = useRef<HTMLDivElement>(null)
  const stage = useRef<HTMLDivElement>(null)
  const box = useScrollBox(frame)
  const [drag, setDrag] = useReducer(reduceDrag, null)
  const [editing, setEditing] = useState<number | null>(null)
  const [draw, setDraw] = useState<{ from: Point; now: Point } | null>(null)
  const scale = fitScale(box, view.slideSize, viewport.zoom)
  const run = (id: string, params: Record<string, unknown> = {}) => {
    if (!readOnly || !session.commands().find((c) => c.id === id)?.replayable) runCommand(session, id, params)
  }
  const point = (event: { clientX: number; clientY: number }): Point | null => {
    const origin = stage.current?.getBoundingClientRect()
    return origin ? toSlide({ x: event.clientX, y: event.clientY }, { x: origin.left, y: origin.top }, scale) : null
  }
  const onPointerDown = (event: PointerEvent) => {
    const at = point(event)
    if (!at || editing) return
    frame.current?.focus()
    if (panel === DRAW_TEXT && !readOnly) {
      event.currentTarget.setPointerCapture(event.pointerId)
      setDraw({ from: at, now: at })
      return
    }
    const hit = shapeAt(view.shapes, at)
    if (!hit) {
      run('edit.deselect')
      return
    }
    run('edit.select', selectionParams(hit, view.selected, event.shiftKey))
    if (hit.locked || readOnly) return
    event.currentTarget.setPointerCapture(event.pointerId)
    setDrag({ shape: hit, from: at, now: at })
  }
  const onPointerMove = (event: PointerEvent) => {
    const at = point(event)
    if (at && draw) setDraw({ ...draw, now: at })
    if (at && drag) setDrag({ ...drag, now: at })
  }
  const onPointerUp = () => {
    if (draw) {
      const rect = rectFrom(draw.from, draw.now)
      setDraw(null)
      setPanel?.(null)
      if (rect) run('insert.textBox', { rect })
      return
    }
    if (!drag) return
    const delta = dragDelta(drag.from, drag.now, 1)
    setDrag(null)
    if (moved(delta, scale)) run('shape.move', { ids: view.selected.length > 0 ? view.selected : [drag.shape.id], dx: delta.x, dy: delta.y })
  }
  const onDoubleClick = (event: MouseEvent) => {
    const at = point(event)
    const hit = at ? shapeAt(view.shapes, at) : null
    if (hit && !readOnly && !hit.locked) setEditing(hit.id)
  }
  const onKeyDown = (event: KeyboardEvent) => {
    if (editing) return
    const step = nudge(event.key, event.shiftKey)
    if (step && view.selected.length > 0) {
      event.preventDefault()
      run('shape.move', { ids: view.selected, dx: step.x, dy: step.y })
    } else if ((event.key === 'Delete' || event.key === 'Backspace') && view.selected.length > 0) {
      event.preventDefault()
      run('edit.delete')
    } else if (event.key === 'PageDown' || event.key === 'PageUp') {
      event.preventDefault()
      run('slide.go', { index: Math.max(0, Math.min(view.slides.length - 1, view.current + (event.key === 'PageDown' ? 1 : -1))) })
    }
  }
  const shift = drag ? dragDelta(drag.from, drag.now, 1) : { x: 0, y: 0 }
  const editedShape = view.shapes.find((shape) => shape.id === editing)
  const only = view.selected.length === 1 ? view.shapes.find((shape) => shape.id === view.selected[0]) : undefined
  const handled = only && !readOnly && resizable(only) ? only : null
  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div ref={frame} tabIndex={0} data-testid="slide-viewport" aria-label={t('office.deck.slide')} className="scroll-thin relative flex min-h-0 flex-1 items-center justify-center overflow-auto bg-muted outline-none focus-visible:ring-2 focus-visible:ring-ring/40 focus-visible:ring-inset dark:bg-sidebar" onKeyDown={onKeyDown}>
        <div
          ref={stage}
          data-testid="slide-stage"
          className="relative shrink-0 select-none border border-border bg-background shadow-sm"
          style={{ width: view.slideSize.w * scale, height: view.slideSize.h * scale }}
          onPointerDown={onPointerDown}
          onPointerMove={onPointerMove}
          onPointerUp={onPointerUp}
          onDoubleClick={onDoubleClick}
        >
          <SlideImage session={session} page={view.current} scale={scale} slide={view.slideSize} revision={view.revision} className="pointer-events-none absolute inset-0" />
          {view.shapes.filter((shape) => view.selected.includes(shape.id)).map((shape) => {
            const dragging = drag?.shape.id === shape.id || (drag && view.selected.includes(shape.id))
            return (
              <div
                key={shape.id}
                data-testid="shape-selection"
                data-shape-id={shape.id}
                className={cn('pointer-events-none absolute border-2 border-primary', dragging && 'bg-primary/10')}
                style={{ left: (shape.x + (dragging ? shift.x : 0)) * scale, top: (shape.y + (dragging ? shift.y : 0)) * scale, width: shape.w * scale, height: shape.h * scale, transform: shape.rot === 0 ? undefined : `rotate(${shape.rot}deg)` }}
              />
            )
          })}
          {draw ? <div data-testid="draw-preview" className="pointer-events-none absolute border border-dashed border-primary" style={{ left: Math.min(draw.from.x, draw.now.x) * scale, top: Math.min(draw.from.y, draw.now.y) * scale, width: Math.abs(draw.now.x - draw.from.x) * scale, height: Math.abs(draw.now.y - draw.from.y) * scale }} /> : null}
          {handled && !editing && !drag ? (
            <ShapeHandles
              key={`${handled.id}:${view.revision}`}
              shape={handled}
              scale={scale}
              onResize={(next) => {
                run('shape.resize', { ids: [handled.id], w: next.w, h: next.h })
                if (next.x !== handled.x || next.y !== handled.y) run('shape.move', { ids: [handled.id], dx: next.x - handled.x, dy: next.y - handled.y })
              }}
              onRotate={() => run('arrange.rotateRight', { ids: [handled.id] })}
            />
          ) : null}
          {editedShape ? (
            <PlainTextarea
              autoFocus
              aria-label={t('office.deck.shapeText')}
              data-testid="shape-editor"
              className="absolute z-10 resize-none rounded-none border-primary px-1 py-0.5 text-base"
              style={{ left: editedShape.x * scale, top: editedShape.y * scale, width: Math.max(editedShape.w * scale, 120), height: Math.max(editedShape.h * scale, 32) }}
              defaultValue={editedShape.text}
              onKeyDown={(event) => {
                event.stopPropagation()
                if (event.key === 'Escape') setEditing(null)
              }}
              onBlur={(event) => {
                run('text.set', { id: editedShape.id, text: event.currentTarget.value })
                setEditing(null)
              }}
            />
          ) : null}
        </div>
      </div>
      <Notes key={`${view.current}:${view.notes}`} notes={view.notes} readOnly={readOnly} label={t('office.deck.notes')} onCommit={(text) => run('slide.notes', { text })} />
    </div>
  )
}

function Notes({ notes, readOnly, label, onCommit }: { notes: string; readOnly: boolean; label: string; onCommit: (text: string) => void }) {
  return (
    <PlainTextarea
      aria-label={label}
      placeholder={label}
      data-testid="slide-notes"
      readOnly={readOnly}
      rows={2}
      className="h-16 shrink-0 resize-none rounded-none border-x-0 border-b-0 text-sm"
      defaultValue={notes}
      onBlur={(event) => {
        if (event.currentTarget.value !== notes) onCommit(event.currentTarget.value)
      }}
    />
  )
}
