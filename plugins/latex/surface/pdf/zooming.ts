import { useEffect, useState, type RefObject } from 'react'
import type { Page } from './pages.ts'

const EDGE = 24
const STEPS = [0.5, 0.67, 0.8, 1, 1.25, 1.5, 2, 3, 4]

export type Zooming = { scale: number; percent: number; isFit: boolean; closer: () => void; farther: () => void; fit: () => void }

export function useZoom(box: RefObject<HTMLElement | null>, pages: readonly Page[]): Zooming {
  const [width, setWidth] = useState(0)
  const [chosen, setChosen] = useState<number | null>(null)
  useEffect(() => {
    if (!box.current) return
    const watch = new ResizeObserver(([entry]) => entry && setWidth(entry.contentRect.width))
    watch.observe(box.current)
    return () => watch.disconnect()
  }, [box])
  const widest = Math.max(1, ...pages.map((page) => page.width))
  const fitting = Math.max(0.1, (width - EDGE) / widest)
  const scale = chosen ?? fitting
  return {
    scale,
    percent: Math.round((scale / (96 / 72)) * 100),
    isFit: chosen === null,
    closer: () => setChosen(STEPS.map((step) => (step * 96) / 72).find((step) => step > scale * 1.02) ?? scale),
    farther: () => setChosen(STEPS.map((step) => (step * 96) / 72).findLast((step) => step < scale * 0.98) ?? scale),
    fit: () => setChosen(null),
  }
}
