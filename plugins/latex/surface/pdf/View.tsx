import { useEffect, useRef, useState } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { useAround } from '../ui/around.ts'
import { Key } from '../ui/Key.tsx'
import { targetOf, type Link } from './links.ts'
import { opened, type Opened } from './pages.ts'
import { Sheet } from './Sheet.tsx'
import { useZoom } from './zooming.ts'

const NEAR = '900px 0px'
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

export function View({ onDownload }: { onDownload: () => void }) {
  const { work, runner, tell } = useAround()
  const say = useWords()
  const { pdf, spots, isBusy, fault, isOld } = useStore(runner.state)
  const { document, pages } = useDocument(pdf, work.surface.assets)
  const { box, near, current } = useNear(pages.length)
  const zoom = useZoom(box, pages)
  const { scale } = zoom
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
  const press = (page: number, x: number, y: number) => void runner.line(page, x, y).then((isFound) => isFound || tell(say(['This place comes from a package, not from your text.', 'Diese Stelle kommt aus einem Paket, nicht aus deinem Text.'])))
  return (
    <section className="view" aria-label={say(['Finished pages', 'Fertige Seiten'])}>
      <header className="strip">
        <span className="count">{pages.length > 0 ? `${Math.min(current, pages.length)} / ${pages.length}` : ''}</span>
        {isOld && pdf ? <span className="ac-chip">{say(['Last good version', 'Letzte gute Fassung'])}</span> : null}
        <span className="room" />
        <Key icon="find" words={['Show the line of the cursor', 'Zeile des Cursors zeigen']} off={!pdf} onPress={() => void runner.show()} />
        <Key icon="zoom-out" words={['Smaller', 'Kleiner']} off={!pdf} onPress={zoom.farther} />
        <button type="button" className="ac-button ac-quiet ac-compact" aria-pressed={zoom.isFit} disabled={!pdf} title={say(['Fit the width', 'An die Breite anpassen'])} onClick={zoom.fit}>
          {pdf ? `${zoom.percent}%` : '–'}
        </button>
        <Key icon="zoom-in" words={['Larger', 'Größer']} off={!pdf} onPress={zoom.closer} />
        <Key icon="download" words={['Download PDF', 'PDF herunterladen']} off={!pdf} onPress={onDownload} />
      </header>
      <div ref={box} className="pages ac-scroll" tabIndex={0}>
        {pages.map((page, at) => (
          <Sheet key={at} page={page} number={at + 1} scale={scale} isNear={near.has(at + 1)} spots={spots.filter((spot) => spot.page === at + 1)} onPress={press} onFollow={follow} />
        ))}
        {pdf ? null : <Waiting isBusy={isBusy} fault={fault} />}
      </div>
    </section>
  )
}

function Waiting({ isBusy, fault }: { isBusy: boolean; fault: string | null }) {
  const { runner } = useAround()
  const say = useWords()
  if (isBusy) return <p className="quiet">{say(['Your page is being set. The first time takes a few seconds longer.', 'Deine Seite wird gesetzt. Das erste Mal dauert ein paar Sekunden länger.'])}</p>
  return (
    <div className="quiet">
      <p>{fault === 'unloaded' ? say(['The typesetter could not be loaded. Check your connection.', 'Der Setzer ließ sich nicht laden. Prüfe deine Verbindung.']) : say(['The finished page will stand here.', 'Hier steht gleich die fertige Seite.'])}</p>
      <button type="button" className="ac-button ac-filled" onClick={() => void runner.run()}>
        {say(['Typeset', 'Setzen'])}
      </button>
    </div>
  )
}
