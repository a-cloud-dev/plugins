import { useEffect, useRef, useState, type KeyboardEvent, type RefObject } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { useAround } from '../ui/around.ts'
import { Key } from '../ui/Key.tsx'
import { targetOf, type Link } from './links.ts'
import { opened, warm, type Opened } from './pages.ts'
import { Sheet } from './Sheet.tsx'
import { Waiting } from './Waiting.tsx'
import { Shown } from './Shown.tsx'
import { useZoom, type Zooming } from './zooming.ts'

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
      const at = sheets.findIndex((sheet) => sheet instanceof HTMLElement && sheet.offsetTop + sheet.offsetHeight / 2 >= root.scrollTop)
      setCurrent(at < 0 ? sheets.length : at + 1)
    }
    root.addEventListener('scroll', look, { passive: true })
    return () => (watch.disconnect(), root.removeEventListener('scroll', look))
  }, [count])
  return { box, near, current }
}

type Props = { onDownload: () => void; onKeep?: () => void; onApart?: () => void; onShow: () => void; onPlace: (page: number, x: number, y: number) => void }

function useTurning(box: RefObject<HTMLDivElement | null>, zoom: Zooming) {
  const go = (page: number) => {
    const sheet = box.current?.querySelector(`[data-page="${page}"]`)
    if (sheet instanceof HTMLElement) box.current?.scrollTo({ top: sheet.offsetTop })
  }
  const step = (by: number) => {
    const { scrollTop = 0 } = box.current ?? {}
    const sheets = [...(box.current?.querySelectorAll('.sheet') ?? [])].flatMap((sheet) => (sheet instanceof HTMLElement ? [sheet.offsetTop] : []))
    const next = by > 0 ? sheets.find((top) => top > scrollTop + 2) : sheets.findLast((top) => top < scrollTop - 2)
    if (next !== undefined) box.current?.scrollTo({ top: next })
  }
  const turn = (event: KeyboardEvent) => {
    if (event.ctrlKey || event.metaKey || event.altKey || !zoom.isFit && /^Arrow/.test(event.key)) return
    const acts: Record<string, () => void> = { ArrowRight: () => step(1), ArrowLeft: () => step(-1), '+': zoom.closer, '=': zoom.closer, '-': zoom.farther, '0': zoom.fit }
    const act = acts[event.key]
    if (!act) return
    event.preventDefault()
    act()
  }
  return { go, turn }
}

type StripProps = Pick<Props, 'onDownload' | 'onKeep' | 'onApart' | 'onShow'> & { pdf: boolean; isOld: boolean; current: number; count: number; zoom: Zooming; onPresent: () => void }

function Strip({ pdf, isOld, current, count, zoom, onDownload, onKeep, onApart, onShow, onPresent }: StripProps) {
  const say = useWords()
  return (
    <header className="strip">
      <span className="count">{count > 0 ? `${Math.min(current, count)} / ${count}` : ''}</span>
      {isOld && pdf ? <span className="ac-chip">{say(['Last good version', 'Letzte gute Fassung'])}</span> : null}
      <span className="room" />
      <Key icon="find" words={['Show the line of the cursor', 'Zeile des Cursors zeigen']} off={!pdf} onPress={onShow} />
      <Key icon="zoom-out" words={['Smaller', 'Kleiner']} off={!pdf} onPress={zoom.farther} />
      <button type="button" className="ac-button ac-quiet ac-compact" aria-pressed={zoom.isFit} disabled={!pdf} title={say(['Fit the width', 'An die Breite anpassen'])} onClick={zoom.fit}>
        {count > 0 ? `${zoom.percent}%` : '–'}
      </button>
      <Key icon="zoom-in" words={['Larger', 'Größer']} off={!pdf} onPress={zoom.closer} />
      <Key icon="slide" words={['Present, one page at a time', 'Präsentieren, Seite für Seite']} off={!pdf} onPress={onPresent} />
      <Key icon="download" words={['Download PDF', 'PDF herunterladen']} off={!pdf} onPress={onDownload} />
      {onKeep ? <Key icon="folder" words={['Save PDF to Files', 'PDF in Dateien speichern']} off={!pdf} onPress={onKeep} /> : null}
      {onApart ? (
        <span className="wide">
          <Key icon="open" words={['Pages in their own window', 'Seiten im eigenen Fenster']} onPress={onApart} />
        </span>
      ) : null}
    </header>
  )
}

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
  const [shown, setShown] = useState<number | null>(null)
  const { go, turn } = useTurning(box, zoom)
  const end = () => {
    if (shown !== null) go(shown)
    setShown(null)
    box.current?.focus()
  }
  const follow = ({ to, address }: Link) => {
    if (address) return void work.surface.open(address).catch(() => undefined)
    if (document) void targetOf(document, pages, to).then((target) => {
      if (target && shown !== null) return setShown(target.page)
      const sheet = target && box.current?.querySelector(`[data-page="${target.page}"]`)
      if (target && sheet instanceof HTMLElement) box.current?.scrollTo({ top: sheet.offsetTop + Math.max(0, target.y - 24) * scale })
    })
  }
  return (
    <section className="view" aria-label={say(['Finished pages', 'Fertige Seiten'])}>
      <Strip pdf={pdf !== null} isOld={isOld} current={current} count={pages.length} zoom={zoom} onDownload={onDownload} onKeep={onKeep} onApart={onApart} onShow={onShow} onPresent={() => setShown(current)} />
      <div ref={box} className="pages ac-scroll" tabIndex={0} onKeyDown={turn}>
        {pages.map((page, at) => (
          <Sheet key={at} page={page} number={at + 1} scale={scale} isNear={near.has(at + 1)} spots={spots.filter((spot) => spot.page === at + 1)} onPress={onPlace} onFollow={follow} />
        ))}
        {pdf ? null : <Waiting />}
      </div>
      {shown !== null && pages.length > 0 ? <Shown pages={pages} page={shown} onPage={setShown} onFollow={follow} onEnd={end} /> : null}
    </section>
  )
}
