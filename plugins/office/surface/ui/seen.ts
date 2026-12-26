import { useLayoutEffect, useState, type RefObject } from 'react'

export type Seen = { top: number; left: number; height: number; width: number }

export function useSeen(area: RefObject<HTMLDivElement | null>): Seen {
  const [seen, setSeen] = useState<Seen>({ top: 0, left: 0, height: 0, width: 0 })
  useLayoutEffect(() => {
    const element = area.current
    if (!element) return
    const read = () => setSeen({ top: element.scrollTop, left: element.scrollLeft, height: element.clientHeight, width: element.clientWidth })
    const watch = new ResizeObserver(read)
    watch.observe(element)
    element.addEventListener('scroll', read, { passive: true })
    return () => {
      watch.disconnect()
      element.removeEventListener('scroll', read)
    }
  }, [area])
  return seen
}
