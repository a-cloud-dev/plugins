import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type RefObject } from 'react'
import { useWords } from '../core/words.ts'
import { useFrame, useHost, useSession, type Host } from './host.ts'
import { arrange, EDGE, fitted, sheetAt, stepped, visible, type Layout } from './layout.ts'
import { Sheet } from './Sheet.tsx'
import { useGesture } from './gesture.ts'
import { Pointer, usePointer } from './Pointer.tsx'

const AHEAD = 1
export const QUIETLY = { preventScroll: true, focusVisible: false }

function useRoom(box: RefObject<HTMLDivElement | null>): readonly [number, number] {
  const [room, setRoom] = useState<readonly [number, number]>([0, 0])
  useLayoutEffect(() => {
    const element = box.current
    if (!element) return
    const read = () => setRoom([element.clientWidth, element.clientHeight])
    const seen = new ResizeObserver(read)
    seen.observe(element)
    read()
    return () => seen.disconnect()
  }, [box])
  return room
}

function useLayout(room: readonly [number, number]): Layout {
  const host = useHost()
  const pages = useSession((state) => state.view.pages)
  const { zoom, fit, page } = useFrame((frame) => frame)
  const widest = useMemo(() => pages.reduce((most, sheet) => Math.max(most, sheet.width), 1), [pages])
  const real = fit && room[0] > 0 ? fitted(fit, pages[page], widest, room) : zoom
  useEffect(() => void (real !== host.frame.get().zoom && host.frame.set({ zoom: real })), [host, real])
  return useMemo(() => arrange(pages, real), [pages, real])
}

function useSteady(box: RefObject<HTMLDivElement | null>, layout: Layout): void {
  const before = useRef(layout)
  useLayoutEffect(() => {
    const element = box.current
    const held = before.current
    before.current = layout
    if (!element || held === layout) return
    const middle = element.scrollTop + element.clientHeight / 2
    const page = Math.min(sheetAt(held, middle), layout.sheets.length - 1)
    const [from, to] = [held.sheets[page], layout.sheets[page]]
    if (!from || !to) return
    const across = held.width > 0 ? (element.scrollLeft + element.clientWidth / 2) / held.width : 0.5
    if (element.scrollTop > 0) element.scrollTop = to.top + ((middle - from.top) / from.height) * to.height - element.clientHeight / 2
    element.scrollLeft = across * layout.width - element.clientWidth / 2
  }, [box, layout])
}

function useWheelZoom(box: RefObject<HTMLDivElement | null>, host: Host): void {
  useEffect(() => {
    const element = box.current
    if (!element) return
    const turn = (event: WheelEvent) => {
      if (!event.ctrlKey && !event.metaKey) return
      event.preventDefault()
      const { zoom } = host.frame.get()
      const next = Math.abs(event.deltaY) < 40 ? zoom * Math.exp(-event.deltaY / 200) : stepped(zoom, event.deltaY < 0 ? 1 : -1)
      host.frame.set({ fit: null, zoom: Math.min(6.4, Math.max(0.1, next)) })
    }
    element.addEventListener('wheel', turn, { passive: false })
    return () => element.removeEventListener('wheel', turn)
  }, [box, host])
}

export type Goer = { current: (to: { page: number; y?: number; box?: readonly number[] }) => void }

function useWhereItWas(host: Host, goer: Goer, layout: Layout, drawn: boolean): void {
  const came = useRef(false)
  const count = layout.sheets.length
  const real = layout.zoom === useFrame((frame) => frame.zoom)
  useLayoutEffect(() => {
    if (!drawn || !real || count === 0) return
    const page = Math.min(host.frame.get().page, count - 1)
    if (!came.current && page > 0) goer.current({ page })
    else if (page !== host.frame.get().page) host.frame.set({ page })
    came.current = true
  }, [host, goer, drawn, real, count])
}

export function Pages({ goer }: { goer: Goer }) {
  const host = useHost()
  const say = useWords()
  const box = useRef<HTMLDivElement>(null)
  const room = useRoom(box)
  const layout = useLayout(room)
  const [top, setTop] = useState(0)
  const tool = useFrame((frame) => frame.tool)
  const dark = useSession((state) => state.view.pages.length === 0)
  useSteady(box, layout)
  useWheelZoom(box, host)
  goer.current = useCallback(
    ({ page, y = 0, box: spot }) => {
      const sheet = layout.sheets[page]
      const element = box.current
      if (!sheet || !element) return
      const scale = sheet.height / (host.session.store.get().view.pages[page]?.height ?? 1)
      const wanted = sheet.top + (spot?.[1] ?? y) * scale
      const inside = spot && wanted > element.scrollTop + 40 && wanted < element.scrollTop + element.clientHeight - 80
      if (!inside) element.scrollTop = spot ? wanted - element.clientHeight / 3 : wanted - (y > 0 ? 24 : EDGE)
      host.frame.set({ page })
    },
    [layout, host],
  )
  const scrolled = () => {
    const element = box.current
    if (!element) return
    setTop(element.scrollTop)
    const page = sheetAt(layout, element.scrollTop + element.clientHeight / 3)
    if (page !== host.frame.get().page) host.frame.set({ page })
  }
  const [first, last] = visible(layout, top, room[1])
  const shown = []
  for (let page = Math.max(0, first - AHEAD); page <= Math.min(layout.sheets.length - 1, last + AHEAD); page += 1) shown.push(page)
  useWhereItWas(host, goer, layout, room[0] > 0)
  const gesture = useGesture(box)
  const pointer = usePointer(box, gesture.handlers)
  useEffect(() => box.current?.focus(QUIETLY), [])
  return (
    <div ref={box} className={`pages tool-${tool}`} tabIndex={0} role="region" aria-label={say(['Pages', 'Seiten'])} aria-busy={dark} onScroll={scrolled} onKeyDown={pointer.onKeyDown} onBlur={pointer.onBlur} {...gesture.handlers}>
      <div className="paper" style={{ height: layout.height, width: Math.max(layout.width, room[0]) }}>
        {shown.map((page) => {
          const placed = layout.sheets[page]
          return placed ? <Sheet key={page} page={page} placed={placed} scale={layout.zoom} window={[top - placed.top, room[1]]} near={Math.abs(page - host.frame.get().page)} left={(Math.max(layout.width, room[0]) - placed.width) / 2} live={gesture.live?.page === page ? gesture.live : null} /> : null
        })}
        {pointer.spot ? <Pointer spot={pointer.spot} held={pointer.held} /> : null}
      </div>
    </div>
  )
}
