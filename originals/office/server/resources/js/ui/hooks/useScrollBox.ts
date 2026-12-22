import { useEffect, useEffectEvent, useState, type RefObject } from 'react'
import { frame } from '../timers'

export type ScrollBox = { top: number; left: number; width: number; height: number }

const EMPTY: ScrollBox = { top: 0, left: 0, width: 0, height: 0 }

export function useScrollBox(ref: RefObject<HTMLElement | null>): ScrollBox {
  const [box, setBox] = useState<ScrollBox>(EMPTY)
  useEffect(() => {
    const element = ref.current
    if (!element) return
    let cancel: (() => void) | null = null
    const read = () => {
      cancel = null
      setBox((known) => {
        const next = { top: element.scrollTop, left: element.scrollLeft, width: element.clientWidth, height: element.clientHeight }
        return known.top === next.top && known.left === next.left && known.width === next.width && known.height === next.height ? known : next
      })
    }
    const schedule = () => {
      cancel ??= frame(read)
    }
    read()
    element.addEventListener('scroll', schedule, { passive: true })
    const observer = new ResizeObserver(schedule)
    observer.observe(element)
    return () => {
      element.removeEventListener('scroll', schedule)
      observer.disconnect()
      cancel?.()
    }
  }, [ref])
  return box
}

export function useScrollTo(ref: RefObject<HTMLElement | null>, top: number | null, token: number): void {
  const scroll = useEffectEvent(() => {
    if (top !== null) ref.current?.scrollTo({ top })
  })
  useEffect(() => scroll(), [token])
}
