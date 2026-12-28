import { useEffect, useMemo, useRef, useState, type MouseEvent, type PointerEvent, type RefObject } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { useSeen, type Seen } from '../ui/seen.ts'
import { Crop, uncropped } from './Crop.tsx'
import { Free } from './Free.tsx'
import { Input } from './Input.tsx'
import { ContextMenu, MiniBar } from './ContextMenu.tsx'
import type { Model } from './model.ts'
import { InkLayer } from './InkLayer.tsx'
import { Others } from './Others.tsx'
import { Beside, ObjectFrame } from './ObjectFrame.tsx'
import { Ruler } from './ruler/Ruler.tsx'
import { Corner, SideRuler } from './ruler/SideRuler.tsx'
import { cssScale, Painter } from './painter.ts'
import { GAP, place, pageAt, tilesOf, within, type Placed, type Tile } from './places.ts'
import { Commented } from './Commented.tsx'
import { Waves } from './Waves.tsx'
import type { Box, TabKind, WordSession } from './session.ts'
import { Marks } from './tables/Marks.tsx'
import { useTables } from './tables/useTables.ts'

type Props = { model: Model; zoom: number; dark: boolean; readOnly: boolean; field: RefObject<HTMLTextAreaElement | null>; onPage: (page: number) => void }

const AHEAD = 600

function Part({ tile, painter, width, scale }: { tile: Tile; painter: Painter; width: number; scale: number }) {
  const canvas = useRef<HTMLCanvasElement>(null)
  const { page, top, height } = tile
  useEffect(() => {
    if (!canvas.current) return
    canvas.current.width = width
    canvas.current.height = height
    return painter.attach(page, top, canvas.current)
  }, [painter, page, top, width, height, scale])
  return <canvas ref={canvas} style={{ top: top / devicePixelRatio, width: width / devicePixelRatio, height: height / devicePixelRatio }} />
}

function Sheet({ at, painter, scale, left, shown }: { at: Placed; painter: Painter; scale: number; left: number; shown: Seen }) {
  const width = Math.round(at.width * devicePixelRatio)
  return (
    <div className="sheet" data-page={at.page + 1} style={{ left: left + at.left, top: at.top, width: at.width, height: at.height }}>
      {tilesOf(at, devicePixelRatio, shown.top - AHEAD, shown.top + shown.height + AHEAD).map((tile) => (
        <Part key={tile.index} tile={tile} painter={painter} width={width} scale={scale} />
      ))}
    </div>
  )
}

function boxStyle([page, x, y, w, h]: Box, placed: readonly Placed[], css: number, left: number) {
  const at = placed[page]
  return at ? { left: left + at.left + x * css, top: at.top + y * css, width: Math.max(w * css, 2), height: h * css } : null
}

type Spot = { page: number; x: number; y: number }

function useDragging(session: WordSession) {
  const drag = useRef<{ next: Spot | null; busy: boolean } | null>(null)
  const follow = async () => {
    const held = drag.current
    if (!held || held.busy) return
    held.busy = true
    while (drag.current === held && held.next) {
      const next = held.next
      held.next = null
      await session.run('caret.set', { ...next, extend: true })
    }
    held.busy = false
  }
  return { drag, follow }
}

type Press = { at: number; x: number; y: number; count: number }

function countPresses(before: Press | null, { timeStamp: at, clientX: x, clientY: y }: PointerEvent): Press {
  const again = before !== null && at - before.at < 450 && Math.hypot(x - before.x, y - before.y) < 6
  return { at, x, y, count: again ? before.count + 1 : 1 }
}

function usePointer(session: WordSession, spot: (event: PointerEvent) => Spot | null, field: RefObject<HTMLTextAreaElement | null>, readOnly: boolean) {
  const { drag, follow } = useDragging(session)
  const last = useRef<Press | null>(null)
  const down = async (event: PointerEvent) => {
    const at = spot(event)
    if (!at || event.button !== 0) return
    event.preventDefault()
    field.current?.focus({ preventScroll: true })
    event.currentTarget.setPointerCapture(event.pointerId)
    const held = { next: null, busy: true }
    drag.current = held
    last.current = countPresses(last.current, event)
    const hit = (await session.run('surface.press', { ...at, extend: event.shiftKey, count: last.current.count, locked: readOnly })) as { text: boolean } | undefined
    if (!hit?.text && drag.current === held) drag.current = null
    held.busy = false
    if ((event.ctrlKey || event.metaKey) && hit?.text) {
      drag.current = null
      return void session.run('surface.follow')
    }
    void follow()
  }
  const move = (event: PointerEvent) => {
    if (!drag.current || event.buttons === 0) return
    drag.current.next = spot(event)
    void follow()
  }
  const up = () => (drag.current = null)
  return { down, move, up }
}

function useFollowCaret(area: RefObject<HTMLDivElement | null>, spot: { left: number; top: number; height: number } | null, revision: number) {
  useEffect(() => {
    const element = area.current
    if (!element || !spot) return
    const margin = 24
    if (spot.top < element.scrollTop + margin) element.scrollTop = spot.top - margin
    else if (spot.top + spot.height > element.scrollTop + element.clientHeight - margin) element.scrollTop = spot.top + spot.height - element.clientHeight + margin
    if (spot.left < element.scrollLeft + margin) element.scrollLeft = spot.left - margin
    else if (spot.left > element.scrollLeft + element.clientWidth - margin) element.scrollLeft = spot.left - element.clientWidth + margin
  }, [area, spot?.left, spot?.top, revision])
}

function usePainter(session: WordSession, layout: { placed: Placed[] }, shown: Seen, css: number, dark: boolean): Painter {
  const latest = useRef({ layout, shown })
  latest.current = { layout, shown }
  const painter = useMemo(
    () =>
      new Painter(session.engine, (page) => {
        const { layout: now, shown: seen } = latest.current
        const top = seen.top - (now.placed[page]?.top ?? 0)
        return { top: top * devicePixelRatio, bottom: (top + seen.height) * devicePixelRatio }
      }),
    [session],
  )
  useMemo(() => painter.rescale(css * devicePixelRatio, dark), [painter, css, dark])
  useEffect(() => session.onView((view) => painter.changed(view)), [session, painter])
  useEffect(() => painter.changed({ ...session.store.get().view, changed: null }), [painter, dark, session])
  return painter
}

export function Pages({ model, zoom, dark, readOnly, field, onPage }: Props) {
  const say = useWords()
  const { session } = model
  const [menu, setMenu] = useState<{ x: number; y: number } | null>(null)
  const area = useRef<HTMLDivElement>(null)
  const view = useStore(session.store, (state) => state.view)
  const shown = useSeen(area)
  const css = cssScale(zoom)
  const { flows } = view
  const web = model.state.shown.mode === 'web'
  useEffect(() => {
    if (web && flows && shown.width > 0) void session.run('surface.flow', { width: shown.width / css })
  }, [session, web, flows, shown.width, css])
  const sizes = view.pages.map((page) => page.join('x')).join()
  const layout = useMemo(() => place(view.pages, css, flows ? 0 : GAP), [sizes, css, flows])
  const left = Math.max(flows ? 0 : 12, (shown.width - layout.width) / 2)
  const painter = usePainter(session, layout, shown, css, dark)
  const spot = (event: { clientX: number; clientY: number }): Spot | null => {
    const frame = area.current?.getBoundingClientRect()
    if (!frame || !area.current) return null
    const x = event.clientX - frame.left + area.current.scrollLeft - left
    const y = event.clientY - frame.top + area.current.scrollTop
    const at = pageAt(layout.placed, y)
    return at ? { page: at.page, x: (x - at.left) / css, y: (y - at.top) / css } : null
  }
  const { down, move, up } = usePointer(session, spot, field, readOnly)
  const tables = useTables({ session, drawn: `${view.revision}:${view.story}:${sizes}`, caret: view.caret, readOnly: readOnly || model.frame.ink.tool !== null, css, spot })
  const caret = view.caret && boxStyle([view.caret[0], view.caret[1], view.caret[2], 0, view.caret[3]], layout.placed, css, left)
  useFollowCaret(area, caret, view.revision)
  const current = pageAt(layout.placed, shown.top + shown.height / 3)?.page ?? 0
  useEffect(() => onPage(current), [current, onPage])
  const context = async (event: MouseEvent<HTMLElement>) => {
    event.preventDefault()
    const { clientX: x, clientY: y } = event
    const at = spot(event)
    const chosen = at && view.marked.some(([page, x, y, w, h]) => page === at.page && at.x >= x && at.x <= x + w && at.y >= y && at.y <= y + h)
    if (at && !chosen && !view.object) await session.run('caret.set', { ...at })
    setMenu({ x, y })
  }
  const [kind, setKind] = useState<TabKind>('left')
  const ruled = model.frame.ruler && !flows
  const [mini, setMini] = useState(false)
  const first = mini && !view.empty && !view.object && !readOnly && !menu ? view.marked[0] : undefined
  const over = first && boxStyle(first, layout.placed, css, left)
  const { cropping } = model.frame
  useEffect(() => void (cropping && !view.object && model.setFrame(uncropped(model.frame))), [cropping, view.object])
  const seen = within(layout.placed, shown.top - AHEAD, shown.top + shown.height + AHEAD)
  const isSeen = ([page]: Box) => page >= (seen[0]?.page ?? 0) && page <= (seen.at(-1)?.page ?? 0)
  const framed = view.object && layout.placed[view.object.page]
  return (
    <div className={ruled ? 'work ruled' : 'work'}>
      {ruled ? <Corner kind={kind} onKind={setKind} /> : null}
      {ruled ? <Ruler model={model} css={css} left={left} scrolled={shown.left} readOnly={readOnly} dark={dark} kind={kind} /> : null}
      {ruled ? <SideRuler model={model} css={css} at={layout.placed[current]} scrolled={shown.top} readOnly={readOnly} dark={dark} /> : null}
      <div className="pages" ref={area} style={{ cursor: tables.cursor }} onKeyDown={() => setMini(false)} onPointerDown={(event) => (setMini(false), tables.press(event) || void down(event))} onPointerMove={(event) => tables.move(event) || (move(event), void tables.hover(event))} onPointerUp={(event) => tables.release(event) || (up(), setMini(event.pointerType === 'mouse'))} onPointerCancel={() => (tables.cancel(), up())} onContextMenu={(event) => void context(event)}>
        <div className="paper" style={{ height: layout.height, width: Math.max(layout.width + (flows ? 0 : 24), shown.width) }}>
          {seen.map((at) => (
            <Sheet key={at.page} at={at} painter={painter} scale={css} left={left} shown={shown} />
          ))}
          <Waves session={session} first={seen[0]?.page ?? 0} last={seen.at(-1)?.page ?? 0} styled={(box) => boxStyle(box, layout.placed, css, left)} />
          {view.object
            ? null
            : view.marked.map((box, index) => {
                const style = isSeen(box) && boxStyle(box, layout.placed, css, left)
                return style ? <i key={index} className="marked" style={style} /> : null
              })}
          {model.frame.pane === 'comments' && model.frame.remark ? <Commented model={model} styled={(box) => isSeen(box) && boxStyle(box, layout.placed, css, left)} /> : null}
          {model.frame.pane === 'protect' || model.state.status.protection ? <Free model={model} styled={(box) => isSeen(box) && boxStyle(box, layout.placed, css, left)} /> : null}
          <Marks marks={tables.marks} styled={(box) => boxStyle(box, layout.placed, css, left)} onHold={tables.hold} />
          {cropping && view.object && framed ? <Crop session={session} held={cropping} object={view.object} at={framed} css={css} left={left} onDone={() => model.setFrame(uncropped(model.frame))} /> : null}
          {view.object && framed && !cropping ? <ObjectFrame session={session} object={view.object} at={framed} css={css} left={left} readOnly={readOnly} /> : null}
          {view.also.map((box) => {
            const style = isSeen(box) && boxStyle(box, layout.placed, css, left)
            return style ? <Beside key={box.join()} style={style} /> : null
          })}
          <Others session={session} area={area} placed={layout.placed} isSeen={isSeen} styled={(box) => boxStyle(box, layout.placed, css, left)} />
          {view.empty && caret && !readOnly ? <i key={`${view.revision}:${caret.left}:${caret.top}`} className="caret" style={{ left: caret.left, top: caret.top, height: caret.height }} /> : null}
          {model.frame.ink.tool && !readOnly ? <InkLayer session={session} ink={model.frame.ink} onInk={(ink) => model.setFrame({ ink })} placed={layout.placed} css={css} left={left} spot={spot} /> : null}
          {over ? (
            <div className="mini-bar" style={{ left: Math.max(shown.left + 8, over.left), top: over.top - shown.top > 48 ? over.top - 44 : over.top + over.height + 28 }} onPointerDown={(event) => event.stopPropagation()}>
              <MiniBar model={model} />
            </div>
          ) : null}
          <Input session={session} label={say(['Document text', 'Text des Dokuments'])} readOnly={readOnly} field={field} left={caret?.left ?? left} top={caret?.top ?? 0} height={caret?.height ?? 16} />
        </div>
      </div>
      {menu ? <ContextMenu model={model} at={menu} onClose={() => setMenu(null)} /> : null}
    </div>
  )
}
