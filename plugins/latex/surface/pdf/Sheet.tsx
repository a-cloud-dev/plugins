import { useEffect, useRef, type MouseEvent } from 'react'
import { TextLayer } from 'pdfjs-dist'
import type { Spot } from '../tex/typesetter.ts'
import type { Page } from './pages.ts'

type Props = { page: Page; number: number; scale: number; isNear: boolean; spots: readonly Spot[]; onPress: (page: number, x: number, y: number) => void }

const MOST_PIXELS = 12_000_000

async function drawn(page: Page, scale: number, signal: AbortSignal): Promise<HTMLCanvasElement | null> {
  const sharp = Math.min(scale * devicePixelRatio, Math.sqrt(MOST_PIXELS / (page.width * page.height)))
  const viewport = page.proxy.getViewport({ scale: sharp })
  const canvas = document.createElement('canvas')
  canvas.width = Math.round(viewport.width)
  canvas.height = Math.round(viewport.height)
  const task = page.proxy.render({ canvas, viewport })
  signal.addEventListener('abort', () => task.cancel())
  return task.promise.then(() => canvas, () => null)
}

export function Sheet({ page, number, scale, isNear, spots, onPress }: Props) {
  const paper = useRef<HTMLDivElement>(null)
  const words = useRef<HTMLDivElement>(null)
  useEffect(() => {
    if (!isNear) return paper.current?.replaceChildren()
    const ending = new AbortController()
    void drawn(page, scale, ending.signal).then((canvas) => canvas && !ending.signal.aborted && paper.current?.replaceChildren(canvas))
    return () => ending.abort()
  }, [page, scale, isNear])
  useEffect(() => {
    const container = words.current
    if (!isNear || !container) return
    container.replaceChildren()
    container.style.setProperty('--total-scale-factor', String(scale))
    const layer = new TextLayer({ textContentSource: page.proxy.streamTextContent(), container, viewport: page.proxy.getViewport({ scale }) })
    void layer.render().catch(() => undefined)
    return () => layer.cancel()
  }, [page, scale, isNear])
  const press = (event: MouseEvent<HTMLDivElement>) => {
    if (!getSelection()?.isCollapsed) return
    const box = event.currentTarget.getBoundingClientRect()
    onPress(number, (event.clientX - box.left) / scale, (event.clientY - box.top) / scale)
  }
  return (
    <div className="sheet" data-page={number} style={{ width: page.width * scale, height: page.height * scale }} onClick={press}>
      <div ref={paper} className="paper" aria-hidden />
      <div ref={words} className="textLayer" />
      {spots.map(({ x, y, width, height }, at) => (
        <div key={at} className="spot" style={{ left: x * scale, top: (y - height) * scale, width: width * scale, height: (height + 3) * scale }} />
      ))}
    </div>
  )
}
