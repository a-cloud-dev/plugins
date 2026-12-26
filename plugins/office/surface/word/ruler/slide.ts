import { useRef, useState, type KeyboardEvent, type PointerEvent } from 'react'
import { SNAP, snapped } from './ticks.ts'

const OFF = 26

type Held = { key: string; value: number; off: boolean }
export type Slide = { key: string; value: number; sign?: 1 | -1; least?: number; most?: number; done: (value: number) => void; away?: () => void }

export function useSlide(css: number, downwards: boolean, readOnly: boolean) {
  const [held, setHeld] = useState<Held | null>(null)
  const from = useRef({ x: 0, y: 0, moved: false })
  const kept = ({ least = -Infinity, most = Infinity }: Slide, value: number) => Math.min(most, Math.max(least, value))
  const slide = (wanted: Slide) => {
    const { key, value, sign = 1, done, away } = wanted
    return {
      onPointerDown: (event: PointerEvent) => {
        event.stopPropagation()
        if (readOnly || event.button !== 0) return
        event.currentTarget.setPointerCapture(event.pointerId)
        from.current = { x: event.clientX, y: event.clientY, moved: false }
        setHeld({ key, value, off: false })
      },
      onPointerMove: (event: PointerEvent) => {
        if (held?.key !== key) return
        const [along, across] = downwards ? [event.clientY - from.current.y, event.clientX - from.current.x] : [event.clientX - from.current.x, event.clientY - from.current.y]
        from.current.moved ||= Math.abs(along) > 2 || Math.abs(across) > OFF
        if (from.current.moved) setHeld({ key, value: kept(wanted, snapped(value + (along / css) * sign)), off: away !== undefined && Math.abs(across) > OFF })
      },
      onPointerUp: () => {
        if (held?.key === key && held.off) away?.()
        else if (held?.key === key && from.current.moved && held.value !== value) done(held.value)
        setHeld(null)
      },
      onPointerCancel: () => setHeld(null),
      onKeyDown: (event: KeyboardEvent) => {
        if (readOnly) return
        if (away && (event.key === 'Delete' || event.key === 'Backspace')) return event.preventDefault(), away()
        const [less, more] = downwards ? ['ArrowUp', 'ArrowDown'] : ['ArrowLeft', 'ArrowRight']
        const by = event.key === more ? SNAP : event.key === less ? -SNAP : 0
        if (!by) return
        event.preventDefault()
        done(kept(wanted, value + by * sign))
      },
    }
  }
  const valueOf = (key: string, value: number) => (held?.key === key ? held.value : value)
  return { slide, valueOf, away: held?.off ? held.key : null }
}
