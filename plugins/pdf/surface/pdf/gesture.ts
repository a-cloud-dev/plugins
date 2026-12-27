import { useEffect, useMemo, useRef, useState, type RefObject } from 'react'
import { useWords } from '../core/words.ts'
import { useHost, type Host } from './host.ts'
import { CSS_SCALE } from './layout.ts'
import type { LiveShape } from './layers/Live.tsx'
import type { Box, Point, Spot, Tool } from './model.ts'
import { hover, MEASURES, setPoint } from './measuring.ts'
import { finish, place, type Drawn } from './strokes.ts'

type Held = { from: Spot; last: Spot; tool: Tool; moved: boolean; pan: { x: number; y: number; left: number; top: number } | null; strokes: Point[][]; unit: 'letter' | 'word' | 'line' }

export type Press = { button: number; target: EventTarget | null; clientX: number; clientY: number; pointerType: string; pointerId: number; movementX: number; movementY: number; shiftKey?: boolean }

export const BY_KEYS = -1
const DRAGGED = 6
export const TEXTUAL = new Set<Tool>(['highlight', 'underline', 'strike', 'cover'])
const AREAS = new Set<Tool>(['rectangle', 'oval', 'field', 'addText', 'link', 'crop'])
const FREE = new Set<Tool>(['draw', 'erase'])
export const POINTS = new Set<Tool>(['note', 'text', 'type', 'check', 'cross', 'dot', 'sign', 'stamp', ...MEASURES])

export function spotOf(box: Element, event: { clientX: number; clientY: number }, host: Host, stay?: number): Spot | null {
  const scale = host.frame.get().zoom * CSS_SCALE
  const under = stay === undefined ? document.elementsFromPoint(event.clientX, event.clientY).find((element) => element.matches('.sheet')) : box.querySelector(`[data-page="${stay}"]`)
  if (!(under instanceof HTMLElement)) return null
  const frame = under.getBoundingClientRect()
  return { page: Number(under.dataset.page), x: (event.clientX - frame.left) / scale, y: (event.clientY - frame.top) / scale }
}

export const spanned = (a: Point, b: Point): Box => [Math.min(a[0], b[0]), Math.min(a[1], b[1]), Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1])]

export type Clicks = { count: number; at: number; x: number; y: number }

export function clicked(before: Clicks | null, x: number, y: number, at: number): Clicks {
  const again = before !== null && at - before.at < 500 && Math.hypot(x - before.x, y - before.y) < 6
  return { count: again ? before.count + 1 : 1, at, x, y }
}

const pointOf = ({ x, y }: Spot): Point => [x, y]

function liveOf(held: Held): LiveShape | null {
  const { tool, from, last } = held
  if (FREE.has(tool)) return { page: from.page, tool, strokes: held.strokes, box: null }
  if (tool === 'line' || tool === 'arrow') return { page: from.page, tool, strokes: [[pointOf(from), pointOf(last)]], box: null }
  return AREAS.has(tool) ? { page: from.page, tool, strokes: [], box: spanned(pointOf(from), pointOf(last)) } : null
}

class Selecting {
  private busy = false
  private wanted: Spot | null = null

  constructor(
    private host: Host,
    private from: Spot,
    private unit: Held['unit'],
  ) {}

  async to(spot: Spot): Promise<void> {
    this.wanted = spot
    if (this.busy) return
    this.busy = true
    while (this.wanted) {
      const next = this.wanted
      this.wanted = null
      await this.host.session.select(this.from, next, this.unit)
    }
    this.busy = false
  }

  async settled(): Promise<void> {
    while (this.busy) await new Promise((resolve) => setTimeout(resolve, 8))
  }
}

export function useGesture(box: RefObject<HTMLDivElement | null>) {
  const host = useHost()
  const say = useWords()
  const [live, setLive] = useState<LiveShape | null>(null)
  const held = useRef<Held | null>(null)
  const choosing = useRef<Selecting | null>(null)
  const pressed = useRef<ReturnType<typeof setTimeout> | null>(null)
  const clicks = useRef<Clicks | null>(null)
  const handlers = useMemo(() => {
    const down = (event: Press) => {
      const element = box.current
      if (!element || event.button > 1 || (event.target as Element).closest('input, select, textarea, button, a, .mini, .writer, [data-handle]')) return
      const spot = spotOf(element, event, host)
      if (pressed.current) clearTimeout(pressed.current)
      if (spot && host.frame.get().side !== 'one') host.frame.set({ page: spot.page })
      const tool = event.button === 1 ? 'hand' : host.frame.get().tool
      host.frame.set({ comment: null, writing: false })
      const touch = event.pointerType === 'touch'
      if (touch && (tool === 'select' || tool === 'hand')) return void (spot && (pressed.current = setTimeout(() => void host.session.select(spot, spot, 'word'), 450)))
      host.session.clear()
      if (!spot && tool !== 'hand') return
      if (event.pointerId !== BY_KEYS) element.setPointerCapture(event.pointerId)
      const from = spot ?? { page: 0, x: 0, y: 0 }
      clicks.current = clicked(clicks.current, event.clientX, event.clientY, performance.now())
      const { count } = clicks.current
      const unit = event.pointerId === BY_KEYS || count === 1 ? 'letter' : count === 2 ? 'word' : 'line'
      const pan = { x: event.clientX, y: event.clientY, left: element.scrollLeft, top: element.scrollTop }
      held.current = { from, last: from, tool, moved: false, pan: tool === 'hand' ? pan : null, strokes: FREE.has(tool) ? [[pointOf(from)]] : [], unit }
      if (tool !== 'select' && !TEXTUAL.has(tool)) return
      choosing.current = new Selecting(host, from, unit)
      if (unit !== 'letter') void choosing.current.to(from)
    }
    const move = (event: Press) => {
      const element = box.current
      const now = held.current
      if (event.pointerType === 'touch' && pressed.current && (Math.abs(event.movementX) > 3 || Math.abs(event.movementY) > 3)) clearTimeout(pressed.current)
      const { tool } = host.frame.get()
      if (element && MEASURES.has(tool) && !now?.pan) {
        const spot = spotOf(element, event, host)
        if (now && spot) now.last = spot
        return void (spot && hover(host, spot, event.shiftKey === true))
      }
      if (!element || !now) return
      if (now.pan) {
        element.scrollLeft = now.pan.left - (event.clientX - now.pan.x)
        element.scrollTop = now.pan.top - (event.clientY - now.pan.y)
        return
      }
      const textual = now.tool === 'select' || TEXTUAL.has(now.tool)
      const spot = spotOf(element, event, host, textual ? undefined : now.from.page)
      if (!spot) return
      now.moved ||= Math.hypot(spot.x - now.from.x, spot.y - now.from.y) > 2 || spot.page !== now.from.page
      now.last = spot
      if (textual) return void (now.moved && choosing.current?.to(spot))
      now.strokes.at(-1)?.push(pointOf(spot))
      setLive(liveOf({ ...now, strokes: now.strokes.map((stroke) => [...stroke]) }))
    }
    const pointed = async ({ from, last }: Held, straight: boolean) => {
      const begun = (host.frame.get().path?.points.length ?? 0) > 0
      if (!begun && (clicks.current?.count ?? 1) > 1) return
      if (!begun) await setPoint(host, from, false, say)
      if (begun || Math.hypot(from.x - last.x, from.y - last.y) > DRAGGED) await setPoint(host, last, straight, say)
    }
    const up = async (straight = false) => {
      if (pressed.current) clearTimeout(pressed.current)
      const now = held.current
      held.current = null
      if (!now || now.pan) return
      const drawn: Drawn = { ...now, box: spanned(pointOf(now.from), pointOf(now.last)) }
      if (MEASURES.has(now.tool)) return pointed(now, straight)
      if (POINTS.has(now.tool)) return place(host, now.tool, now.from)
      if (now.tool === 'select') return
      await choosing.current?.settled()
      await finish(host, drawn)
      setLive(null)
    }
    const cancel = () => {
      held.current = null
      if (pressed.current) clearTimeout(pressed.current)
      setLive(null)
    }
    return { onPointerDown: down, onPointerMove: move, onPointerUp: (event?: { shiftKey: boolean }) => void up(event?.shiftKey), onPointerCancel: cancel }
  }, [box, host, say])
  useEffect(() => () => void (pressed.current && clearTimeout(pressed.current)), [])
  return { handlers, live }
}
