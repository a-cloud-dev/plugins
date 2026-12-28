import { useEffect, useMemo, useRef, type KeyboardEvent, type PointerEvent, type RefObject } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { ChartTexts } from './ChartTexts.tsx'
import { CellInput } from './CellInput.tsx'
import { forgetWidths } from './draw/fonts.ts'
import type { Ringed } from './draw/painter.ts'
import { ErrorCard } from './ErrorCard.tsx'
import { FilterMenu } from './FilterMenu.tsx'
import { references } from './formula.ts'
import { Grips } from './Grips.tsx'
import { TableGrip } from './TableGrip.tsx'
import { Menu } from './Menu.tsx'
import type { Model } from './model.ts'
import { areaName } from './names.ts'
import { Others, ringsOfOthers } from './Others.tsx'
import { Asking, ListButton } from './Overlays.tsx'
import type { Pointer } from './pointer.ts'
import { Remarks } from './Remarks.tsx'
import { ShapeText } from './ShapeText.tsx'
import type { Stage } from './stage.ts'
import { placeKey } from './session.ts'
import type { Suggestions } from './Suggest.tsx'
import { ThingFrame } from './ThingFrame.tsx'
import { coloursOf, ringColour } from './Typed.tsx'
import type { Written } from './editing.ts'

type Props = { model: Model; stage: Stage; pointer: Pointer; field: RefObject<HTMLTextAreaElement | null>; suggestions: Suggestions; onKey: (event: KeyboardEvent) => void }

const HOLD_MS = 520

function ringsOf(now: Written, sheets: readonly { name: string }[], sheet: number, dark: boolean): Ringed[] {
  const colours = coloursOf(now.text)
  const own = sheets[now.sheet]?.name
  return references(now.text).flatMap(({ sheet: name, area }) => {
    if ((name ?? own)?.toLowerCase() !== sheets[sheet]?.name.toLowerCase()) return []
    const colour = ringColour(colours.get(`${name ?? ''}!${area.join()}`) ?? 0, dark)
    return [{ area, colour, fill: `${colour}1f` }]
  })
}

function useScene({ model, stage }: Props, dark: boolean): void {
  const { state, editing, frame, readOnly, zoom } = model
  const now = useStore(editing.store, (held) => held.now)
  const { sheet, sheets } = state.view
  const others = useStore(model.session.near, (near) => near.others)
  const rings = useMemo(() => [...ringsOfOthers(others, sheet), ...frame.rings, ...(now ? ringsOf(now, sheets, sheet, dark) : [])], [now?.text, sheets, sheet, dark, frame.rings, others])
  const left = useStore(editing.store, (held) => held.left)
  const closed = now ?? left
  const hidden = closed && closed.sheet === sheet ? closed.cell : null
  useEffect(() => stage.set({ zoom, dark, readOnly, hidden, rings, arrows: frame.arrows, writing: frame.writing?.id ?? null }), [stage, zoom, dark, readOnly, hidden, rings, frame.arrows, frame.writing])
}

function useReveal({ model, stage }: Props): void {
  const { session } = model
  const { view } = model.state
  const { edge } = view
  const key = placeKey(view)
  const first = useRef(key)
  useEffect(() => {
    if (session.carried === key) first.current = key
    if (first.current === key || stage.dragging || !edge) return
    first.current = key
    stage.reveal(edge)
  }, [key, edge, stage])
}

function useHolding(menu: (at: { x: number; y: number }) => void) {
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null)
  const stop = () => {
    if (timer.current) clearTimeout(timer.current)
    timer.current = null
  }
  const start = (event: PointerEvent) => {
    stop()
    const at = { x: event.clientX, y: event.clientY }
    if (event.pointerType !== 'mouse') timer.current = setTimeout(() => menu(at), HOLD_MS)
  }
  return { start, stop }
}

export function Grid(props: Props) {
  const { model, stage, pointer, field, suggestions, onKey } = props
  const { session, state, frame, change, readOnly, editing } = model
  const say = useWords()
  const [area, canvas, scroller, sizer, filterAt] = [useRef<HTMLDivElement>(null), useRef<HTMLCanvasElement>(null), useRef<HTMLDivElement>(null), useRef<HTMLDivElement>(null), useRef<HTMLElement>(null)]
  const dark = model.dark && !frame.white
  useEffect(() => {
    if (!area.current || !canvas.current || !scroller.current || !sizer.current) return
    const loaded = () => {
      forgetWidths()
      stage.paint()
    }
    document.fonts.addEventListener('loadingdone', loaded)
    const detach = stage.attach({ area: area.current, canvas: canvas.current, scroller: scroller.current, sizer: sizer.current })
    return () => {
      document.fonts.removeEventListener('loadingdone', loaded)
      detach()
    }
  }, [stage, session])
  useScene(props, dark)
  useReveal(props)
  const menu = async (at: { x: number; y: number }) => {
    await pointer.under(at)
    change({ menu: at })
  }
  const byKey = () => {
    const at = stage.framed(state.view.cell.frame)
    const { left = 0, top = 0 } = area.current?.getBoundingClientRect() ?? {}
    if (at) change({ menu: { x: left + at.left + at.width / 2, y: top + at.top + at.height } })
  }
  const holding = useHolding((at) => {
    pointer.cancel()
    void menu(at)
  })
  const leave = (event: PointerEvent) => {
    holding.stop()
    pointer.up(event)
    if (event.pointerType === 'mouse' && !frame.menu) field.current?.focus({ preventScroll: true })
    if (frame.painter) {
      change({ painter: false })
      setTimeout(() => void session.run('edit.formatPainter', { apply: session.store.get().view.ranges.map(areaName).join(',') }), 60)
    }
  }
  const chosen = state.window?.objects.find(({ kind, id }) => kind === state.chosen?.kind && id === state.chosen.id)
  const { writing } = frame
  const written = writing && writing.sheet === state.view.sheet && !readOnly ? state.window?.objects.find(({ kind, id }) => kind === 'shape' && id === writing.id) : null
  const filter = frame.filter && stage.framed(stage.cellFrame(frame.filter.row, frame.filter.col) ?? state.view.cell.frame)
  return (
    <div ref={area} className={frame.painter ? 'cells painting' : 'cells'}>
      <canvas ref={canvas} aria-hidden />
      <div
        ref={scroller}
        className="cells-scroll"
        role="grid"
        aria-label={state.view.sheets[state.view.sheet]?.name ?? say(['Sheet', 'Blatt'])}
        aria-readonly={readOnly}
        onPointerDown={(event) => {
          const box = event.currentTarget
          const { left, top } = box.getBoundingClientRect()
          if (event.clientX - left > box.clientWidth || event.clientY - top > box.clientHeight) return
          holding.start(event)
          pointer.down(event)
        }}
        onPointerMove={(event) => {
          if (event.pointerType !== 'mouse') holding.stop()
          pointer.move(event)
        }}
        onPointerUp={leave}
        onPointerCancel={() => (holding.stop(), pointer.cancel())}
        onDoubleClick={pointer.double}
        onContextMenu={(event) => {
          event.preventDefault()
          void menu({ x: event.clientX, y: event.clientY })
        }}
        onDragOver={(event) => event.preventDefault()}
        onDrop={(event) => {
          event.preventDefault()
          if (!readOnly) model.drop([...event.dataTransfer.files])
        }}
      >
        <div ref={sizer} />
      </div>
      {chosen ? <ThingFrame stage={stage} pointer={pointer} thing={chosen} readOnly={readOnly} /> : null}
      {chosen?.chart && !readOnly ? <ChartTexts key={chosen.id} model={model} stage={stage} thing={chosen} /> : null}
      {writing && written ? <ShapeText key={writing.id} model={model} stage={stage} thing={written} typed={writing.typed} dark={dark} /> : null}
      <Others stage={stage} model={model} />
      <Grips stage={stage} model={model} pointer={pointer} />
      {model.readOnly ? null : <TableGrip stage={stage} model={model} pointer={pointer} />}
      <Remarks model={model} stage={stage} isFree={!editing.now && !chosen} />
      {state.view.cell.error && !editing.now && !chosen && !frame.menu ? <ErrorCard key={`${state.view.sheet} ${state.view.cell.name}`} model={model} stage={stage} onLeave={() => field.current?.focus({ preventScroll: true })} /> : null}
      {state.view.cell.list && !readOnly ? <ListButton model={model} stage={stage} open={frame.list} onOpen={(list) => change({ list })} /> : null}
      <CellInput model={model} stage={stage} dark={dark} field={field} suggestions={suggestions} onKey={onKey} onMenu={byKey} />
      {frame.filter && filter ? (
        <>
          <i ref={filterAt} style={{ position: 'absolute', left: Math.max(0, filter.left + filter.width - 24), top: filter.top, width: 0, height: filter.height }} />
          <FilterMenu key={frame.filter.col} model={model} col={frame.filter.col} anchor={filterAt} onClose={() => (change({ filter: null }), field.current?.focus({ preventScroll: true }))} />
        </>
      ) : null}
      {frame.menu ? <Menu model={model} at={frame.menu} onClose={() => change({ menu: null })} /> : null}
      <Asking editing={editing} />
      <p className="spoken" aria-live="polite">
        {editing.now ? '' : `${state.view.cell.name} ${state.view.cell.shown}`}
      </p>
    </div>
  )
}
