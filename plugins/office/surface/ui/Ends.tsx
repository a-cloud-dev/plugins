import { ChevronLeft, ChevronRight } from 'lucide-react'
import { useEffect, useState, type RefObject } from 'react'
import { useWords } from '../core/words.ts'

const PART = 0.7

export function Ends({ area, watched }: { area: RefObject<HTMLElement | null>; watched: unknown }) {
  const say = useWords()
  const [hidden, setHidden] = useState({ before: false, after: false })
  useEffect(() => {
    const element = area.current
    if (!element) return
    const look = () => {
      const before = element.scrollLeft > 1
      const after = element.scrollLeft + element.clientWidth < element.scrollWidth - 1
      setHidden((old) => (old.before === before && old.after === after ? old : { before, after }))
    }
    look()
    element.addEventListener('scroll', look, { passive: true })
    const size = new ResizeObserver(look)
    size.observe(element)
    return () => {
      element.removeEventListener('scroll', look)
      size.disconnect()
    }
  }, [area, watched])
  const move = (way: number) => area.current?.scrollBy({ left: way * PART * area.current.clientWidth })
  return (
    <>
      {hidden.before ? (
        <button type="button" className="end before" aria-label={say(['Scroll ribbon to the left', 'Menüband nach links schieben'])} onClick={() => move(-1)}>
          <ChevronLeft size={14} aria-hidden />
        </button>
      ) : null}
      {hidden.after ? (
        <button type="button" className="end after" aria-label={say(['Scroll ribbon to the right', 'Menüband nach rechts schieben'])} onClick={() => move(1)}>
          <ChevronRight size={14} aria-hidden />
        </button>
      ) : null}
    </>
  )
}
