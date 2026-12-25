import { useEffect, useLayoutEffect, useMemo, useRef, useState, type RefObject } from 'react'
import { useWords } from '../core/words.ts'
import { clampZoom } from '../ui/Zoom.tsx'
import { insertPicture } from './clipboard.ts'
import { Crop } from './Crop.tsx'
import { Input } from './Input.tsx'
import { fitting, lensOf, onScreen, onSlide, type Lens } from './lens.ts'
import { Menu, MiniBar, type Spot } from './Menu.tsx'
import type { Model } from './model.ts'
import { Waves } from './Waves.tsx'
import { Others } from './Others.tsx'
import { Overlay } from './Overlay.tsx'
import { Painter } from './painter.ts'
import { usePointer } from './pointer.ts'
import { Rulers } from './Ruler.tsx'
import type { View } from './types.ts'

type Room = { width: number; height: number; x: number; y: number }

function useRoom(area: RefObject<HTMLDivElement | null>): Room {
  const [room, setRoom] = useState<Room>({ width: 0, height: 0, x: 0, y: 0 })
  useLayoutEffect(() => {
    const element = area.current
    if (!element) return
    const read = () => setRoom({ width: element.clientWidth, height: element.clientHeight, x: element.scrollLeft, y: element.scrollTop })
    const watch = new ResizeObserver(read)
    watch.observe(element)
    element.addEventListener('scroll', read, { passive: true })
    return () => {
      watch.disconnect()
      element.removeEventListener('scroll', read)
    }
  }, [area])
  return room
}

function useZooming(area: RefObject<HTMLDivElement | null>, zoom: RefObject<number>, change: Model['change']) {
  useEffect(() => {
    const element = area.current
    if (!element) return
    const turned = (event: WheelEvent) => {
      if (!event.ctrlKey && !event.metaKey) return
      event.preventDefault()
      change({ fit: false, zoom: clampZoom(zoom.current * Math.exp(-event.deltaY / 400)) })
    }
    element.addEventListener('wheel', turned, { passive: false })
    return () => element.removeEventListener('wheel', turned)
  }, [area, zoom, change])
}

function barSpot(view: View, lens: Lens, room: Room): { left: number; top: number } | null {
  const first = view.text && !view.text.empty && !view.text.notes ? view.text.marked[0] : undefined
  if (!first) return null
  const top = Math.min(...first.map((at) => onScreen(lens, at)[1]))
  const left = Math.min(...first.map((at) => onScreen(lens, at)[0]))
  const bottom = Math.max(...(view.text?.marked.flat() ?? []).map((at) => onScreen(lens, at)[1]))
  return { left: Math.max(room.x + 8, Math.min(left, room.x + room.width - 330)), top: top - room.y > 48 ? top - 44 : bottom + 12 }
}

export function Stage({ model, onZoomed }: { model: Model; onZoomed: (zoom: number) => void }) {
  const say = useWords()
  const { session, state, frame, field, readOnly, change } = model
  const { view } = state
  const area = useRef<HTMLDivElement>(null)
  const canvas = useRef<HTMLCanvasElement>(null)
  const room = useRoom(area)
  const zoom = frame.fit && room.width ? fitting(view.size, [room.width, room.height]) : frame.zoom
  const lens = useMemo(() => lensOf(view.size, zoom, [room.width, room.height]), [view.size[0], view.size[1], zoom, room.width, room.height])
  const latest = useRef(lens)
  latest.current = lens
  const held = useRef(zoom)
  held.current = zoom
  useEffect(() => onZoomed(zoom), [zoom, onZoomed])
  useZooming(area, held, change)
  const painter = useMemo(() => new Painter(session), [session])
  useEffect(() => {
    painter.attach(canvas.current)
    return () => painter.attach(null)
  }, [painter])
  useLayoutEffect(() => painter.look({ lens, x: room.x, y: room.y, width: room.width, height: room.height }), [painter, lens, room])
  const { place, ...pointer } = usePointer({ session, lens: latest, field, readOnly })
  const [menu, setMenu] = useState<Spot | null>(null)
  const [quiet, setQuiet] = useState(true)
  const bar = quiet || readOnly || menu ? null : barSpot(view, lens, room)
  const context = async (event: { clientX: number; clientY: number; preventDefault: () => void; currentTarget: Element }) => {
    event.preventDefault()
    const box = event.currentTarget.getBoundingClientRect()
    const [x, y] = onSlide(lens, event.clientX - box.left, event.clientY - box.top)
    const at: Spot = { x: event.clientX, y: event.clientY, slide: [x, y] }
    await session.press({ kind: 'contextClick', x, y, mods: { shift: false, alt: false, cmd: false }, tol: 5 / lens.scale })
    setMenu(at)
  }
  const drop = (files: readonly File[]) => files.filter(({ type }) => type.startsWith('image/')).forEach((file) => void insertPicture(session, file))
  return (
    <div className={frame.ruler ? 'stage ruled' : 'stage'}>
      {frame.ruler ? <Rulers model={model} lens={lens} x={room.x} y={room.y} /> : null}
      <div className="view">
        <canvas ref={canvas} aria-hidden />
        <div className="scroller" ref={area} onDragOver={(event) => event.preventDefault()} onDrop={(event) => (event.preventDefault(), readOnly || drop([...event.dataTransfer.files]))}>
          <div
            className={view.shapes.length || view.drawing.tool.kind !== 'select' ? 'held board' : 'board'}
            role="application"
            aria-label={say([`Slide ${view.first + view.slide}`, `Folie ${view.first + view.slide}`])}
            style={{ width: lens.width, height: lens.height }}
            {...pointer}
            onPointerDown={(event) => (setQuiet(true), pointer.onPointerDown(event))}
            onPointerUp={(event) => (pointer.onPointerUp(event), setQuiet(event.pointerType !== 'mouse'))}
            onContextMenu={(event) => void context(event)}
            onKeyDown={() => setQuiet(true)}
          >
            <Overlay view={view} lens={lens} gridlines={frame.gridlines} guides={frame.guides} readOnly={readOnly} onComment={() => change({ pane: 'comments' })} />
            <Waves model={model} lens={lens} />
            {view.target.kind === 'slides' ? <Others model={model} lens={lens} /> : null}
            <Input model={model} lens={lens} field={field} />
            {frame.cropping && state.status.shape?.is === 'picture' ? <Crop key={state.status.shape.data.id} model={model} place={state.status.shape.place} lens={lens} /> : null}
            {bar ? (
              <div className="mini-bar" style={bar} onPointerDown={(event) => event.stopPropagation()} onPointerUp={(event) => event.stopPropagation()}>
                <MiniBar model={model} />
              </div>
            ) : null}
          </div>
        </div>
      </div>
      {menu ? <Menu model={model} at={menu} onClose={() => (setMenu(null), model.focus())} /> : null}
    </div>
  )
}
