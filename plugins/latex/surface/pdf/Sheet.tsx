import { useEffect, useRef, useState, type MouseEvent } from 'react'
import { TextLayer } from 'pdfjs-dist'
import { useWords } from '../core/words.ts'
import type { Spot } from '../tex/typesetter.ts'
import { linksOf, type Link } from './links.ts'
import type { Page } from './pages.ts'

type Props = { page: Page; number: number; scale: number; isNear: boolean; spots: readonly Spot[]; onPress: (page: number, x: number, y: number) => void; onFollow: (link: Link) => void }

const MOST_PIXELS = 12_000_000
const MOST_MARKED = 0.4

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

export function Sheet({ page, number, scale, isNear, spots, onPress, onFollow }: Props) {
  const say = useWords()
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
  const [links, setLinks] = useState<readonly Link[]>([])
  useEffect(() => {
    if (!isNear) return
    let isLatest = true
    void linksOf(page).then((found) => isLatest && setLinks(found), () => undefined)
    return () => {
      isLatest = false
    }
  }, [page, isNear])
  const press = (event: MouseEvent<HTMLDivElement>) => {
    getSelection()?.removeAllRanges()
    const box = event.currentTarget.getBoundingClientRect()
    onPress(number, (event.clientX - box.left) / scale, (event.clientY - box.top) / scale)
  }
  return (
    <div className="sheet" data-page={number} style={{ width: page.width * scale, height: page.height * scale }} onDoubleClick={press}>
      <div ref={paper} className="paper" aria-hidden />
      <div ref={words} className="textLayer" />
      {links.map((link, at) => (
        <button key={at} type="button" className="link" aria-label={link.address ?? say(['Go there', 'Dorthin'])} title={link.address ?? undefined} style={{ left: link.x * scale, top: link.y * scale, width: link.width * scale, height: link.height * scale }} onClick={() => onFollow(link)} onDoubleClick={(event) => event.stopPropagation()} />
      ))}
      {spots.filter(({ width, height }) => width * height < page.width * page.height * MOST_MARKED).map(({ x, y, width, height }, at) => (
        <div key={at} className="spot" style={{ left: x * scale, top: (y - height) * scale, width: width * scale, height: (height + 3) * scale }} />
      ))}
    </div>
  )
}
