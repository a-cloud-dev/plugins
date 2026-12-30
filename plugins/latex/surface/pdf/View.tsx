import { useEffect, useRef, useState } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { useAround } from '../ui/around.ts'
import { Key } from '../ui/Key.tsx'
import { targetOf, type Link } from './links.ts'
import { opened, warm, type Opened } from './pages.ts'
import { Sheet } from './Sheet.tsx'
import { Waiting } from './Waiting.tsx'
import { useZoom } from './zooming.ts'

const NEAR = '60% 0px'
const NONE: Opened = { document: null, pages: [] }

function useDocument(bytes: Uint8Array<ArrayBuffer> | null, assets: string): Opened {
  const [held, setHeld] = useState<Opened | null>(null)
  useEffect(() => {
    if (!bytes) return
    let isLatest = true
    void opened(bytes, assets).then((next) => {
      if (!isLatest) return void next.document?.loadingTask.destroy()
      setHeld((before) => {
        if (before) setTimeout(() => void before.document?.loadingTask.destroy(), 2000)
        return next
      })
    }, () => undefined)
    return () => {
      isLatest = false
    }
  }, [bytes, assets])
  return held ?? NONE
}

function useNear(count: number) {
  const box = useRef<HTMLDivElement>(null)
  const [near, setNear] = useState<ReadonlySet<number>>(new Set([1, 2]))
  const [current, setCurrent] = useState(1)
  useEffect(() => {
    const root = box.current
    if (!root) return
    const numberOf = (element: Element) => (element instanceof HTMLElement ? Number(element.dataset.page) : 0)
    const watch = new IntersectionObserver(
      (entries) =>
        setNear((before) => {
          const next = new Set(before)
          for (const { target, isIntersecting } of entries) next[isIntersecting ? 'add' : 'delete'](numberOf(target))
          return next
        }),
      { root, rootMargin: NEAR },
    )
    const sheets = [...root.querySelectorAll('.sheet')]
    for (const sheet of sheets) watch.observe(sheet)
    const look = () => {
      const middle = root.scrollTop + root.clientHeight / 2
      const at = sheets.findLastIndex((sheet) => sheet instanceof HTMLElement && sheet.offsetTop <= middle)
      setCurrent(Math.max(1, at + 1))
    }
    root.addEventListener('scroll', look, { passive: true })
    return () => (watch.disconnect(), root.removeEventListener('scroll', look))
  }, [count])
  return { box, near, current }
}

type Props = { onDownload: () => void; onKeep?: () => void; onApart?: () => void; onShow: () => void; onPlace: (page: number, x: number, y: number) => void }

export function View({ onDownload, onKeep, onApart, onShow, onPlace }: Props) {
  const { work, runner } = useAround()
  const say = useWords()
  const { pdf, spots, isOld } = useStore(runner.state)
  const { document, pages } = useDocument(pdf, work.surface.assets)
  const { box, near, current } = useNear(pages.length)
  const zoom = useZoom(box, pages)
  const { scale } = zoom
  useEffect(() => warm(work.surface.assets), [work])
  useEffect(() => {
    const [first] = spots
    const sheet = first && box.current?.querySelector(`[data-page="${first.page}"]`)
    if (first && sheet instanceof HTMLElement && box.current) box.current.scrollTo({ top: sheet.offsetTop + first.y * scale - box.current.clientHeight / 3, behavior: 'smooth' })
  }, [spots])
  const follow = ({ to, address }: Link) => {
    if (address) return void work.surface.open(address).catch(() => undefined)
    if (document) void targetOf(document, pages, to).then((target) => {
      const sheet = target && box.current?.querySelector(`[data-page="${target.page}"]`)
      if (target && sheet instanceof HTMLElement) box.current?.scrollTo({ top: sheet.offsetTop + Math.max(0, target.y - 24) * scale })
    })
  }
  return (
    <section className="view" aria-label={say(['Finished pages', 'Fertige Seiten'])}>
      <header className="strip">
        <span className="count">{pages.length > 0 ? `${Math.min(current, pages.length)} / ${pages.length}` : ''}</span>
        {isOld && pdf ? <span className="ac-chip">{say(['Last good version', 'Letzte gute Fassung'])}</span> : null}
        <span className="room" />
        <Key icon="find" words={['Show the line of the cursor', 'Zeile des Cursors zeigen']} off={!pdf} onPress={onShow} />
        <Key icon="zoom-out" words={['Smaller', 'Kleiner']} off={!pdf} onPress={zoom.farther} />
        <button type="button" className="ac-button ac-quiet ac-compact" aria-pressed={zoom.isFit} disabled={!pdf} title={say(['Fit the width', 'An die Breite anpassen'])} onClick={zoom.fit}>
          {pages.length > 0 ? `${zoom.percent}%` : '–'}
        </button>
        <Key icon="zoom-in" words={['Larger', 'Größer']} off={!pdf} onPress={zoom.closer} />
        <Key icon="download" words={['Download PDF', 'PDF herunterladen']} off={!pdf} onPress={onDownload} />
        {onKeep ? <Key icon="folder" words={['Save PDF to Files', 'PDF in Dateien speichern']} off={!pdf} onPress={onKeep} /> : null}
        {onApart ? (
          <span className="wide">
            <Key icon="open" words={['Pages in their own window', 'Seiten im eigenen Fenster']} onPress={onApart} />
          </span>
        ) : null}
      </header>
      <div ref={box} className="pages ac-scroll" tabIndex={0}>
        {pages.map((page, at) => (
          <Sheet key={at} page={page} number={at + 1} scale={scale} isNear={near.has(at + 1)} spots={spots.filter((spot) => spot.page === at + 1)} onPress={onPlace} onFollow={follow} />
        ))}
        {pdf ? null : <Waiting />}
      </div>
    </section>
  )
}
