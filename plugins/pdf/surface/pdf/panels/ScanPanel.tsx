import { useCallback, useEffect, useRef, useState } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { useHost, useSession } from '../host.ts'
import { readScans, scansOf, type Outcome } from '../reading.ts'
import type { Scan } from '../scans.ts'
import { PanelFrame } from './Panel.tsx'

const NAMED = 12

const pagesIn = (count: number): Words => (count === 1 ? ['1 page', '1 Seite'] : [`${count} pages`, `${count} Seiten`])

function Told({ outcome }: { outcome: Outcome }) {
  const say = useWords()
  const { pages, words, empty } = outcome
  return (
    <div role="status" className="outcome">
      {pages > 0 ? <p>{say([`${words} words were read on ${pagesIn(pages)[0]}. You can now search, mark and copy them.`, `${words} Wörter auf ${pagesIn(pages)[1]} gelesen. Du kannst sie jetzt suchen, markieren und kopieren.`])}</p> : null}
      {empty > 0 ? <p>{say([`No text was found on ${pagesIn(empty)[0]}.`, `Auf ${pagesIn(empty)[1]} wurde kein Text gefunden.`])}</p> : null}
    </div>
  )
}

function Running({ done, all, onStop }: { done: number; all: number; onStop: () => void }) {
  const say = useWords()
  const stop = useRef<HTMLButtonElement>(null)
  useEffect(() => stop.current?.focus(), [])
  const words = say([`Page ${Math.min(done + 1, all)} of ${all}`, `Seite ${Math.min(done + 1, all)} von ${all}`])
  return (
    <div className="running">
      <p role="status">{words}</p>
      <progress max={all} value={done > 0 ? done : undefined} aria-label={say(['Reading', 'Text wird gelesen'])} />
      <button ref={stop} type="button" onClick={onStop}>
        {say(['Stop', 'Anhalten'])}
      </button>
      <p className="soft">{say(['What has been read by then stays.', 'Was bis dahin gelesen ist, bleibt.'])}</p>
    </div>
  )
}

function useScans() {
  const host = useHost()
  const every = useSession((state) => state.every)
  const [scans, setScans] = useState<Scan[] | null>(null)
  useEffect(() => {
    let gone = false
    void scansOf(host).then((found) => gone || setScans(found ?? []))
    return () => void (gone = true)
  }, [host, every])
  return scans
}

function Offer({ scans, off, onRead }: { scans: readonly Scan[]; off: boolean; onRead: () => void }) {
  const say = useWords()
  const { go } = useHost()
  const waiting = scans.filter(({ read }) => !read)
  if (scans.length === 0) return <p role="status">{say(['No page of this file is a scan. Its text can already be searched.', 'Keine Seite dieser Datei ist ein Scan. Ihr Text lässt sich schon durchsuchen.'])}</p>
  if (waiting.length === 0) return <p role="status">{say(['Every scan in this file has been read.', 'Alle Scans in dieser Datei sind gelesen.'])}</p>
  return (
    <>
      <p role="status">{waiting.length === 1 ? say(['1 page is only a picture.', '1 Seite ist nur ein Bild.']) : say([`${waiting.length} pages are only pictures.`, `${waiting.length} Seiten sind nur Bilder.`])}</p>
      <div className="numbers">
        {waiting.slice(0, NAMED).map(({ page }) => (
          <button key={page} type="button" aria-label={say([`Go to page ${page + 1}`, `Zu Seite ${page + 1}`])} onClick={() => go({ page })}>
            {page + 1}
          </button>
        ))}
        {waiting.length > NAMED ? <span aria-hidden>…</span> : null}
      </div>
      <button type="button" className="filled" disabled={off} onClick={onRead}>
        {say(['Recognise text', 'Text erkennen'])}
      </button>
    </>
  )
}

export function ScanPanel() {
  const host = useHost()
  const say = useWords()
  const scans = useScans()
  const running = useRef<AbortController | null>(null)
  const [busy, setBusy] = useState<{ done: number; all: number } | null>(null)
  const [outcome, setOutcome] = useState<Outcome | null>(null)
  useEffect(() => () => running.current?.abort(), [])
  const seen = outcome !== null && scans?.filter((scan) => !scan.read).length === outcome.empty
  const read = useCallback(async () => {
    if (!scans || running.current) return
    const stop = new AbortController()
    const all = scans.filter((scan) => !scan.read).length
    running.current = stop
    setOutcome(null)
    setBusy({ done: 0, all })
    const made = await readScans(host, scans, stop.signal, (done) => setBusy({ done, all }))
    running.current = null
    setBusy(null)
    setOutcome(made)
  }, [host, scans])
  return (
    <PanelFrame words={['Recognise text', 'Text erkennen']}>
      <p className="soft">{say(['Makes scanned pages searchable. The pages keep their look, and nothing leaves your browser. German and English are read.', 'Macht gescannte Seiten durchsuchbar. Die Seiten sehen aus wie vorher, und nichts verlässt deinen Browser. Gelesen werden Deutsch und Englisch.'])}</p>
      {scans === null ? <p role="status">{say(['Looking for scans…', 'Scans werden gesucht …'])}</p> : null}
      {scans && !busy && !seen ? <Offer scans={scans} off={!host.file.writable} onRead={() => void read()} /> : null}
      {busy ? <Running {...busy} onStop={() => running.current?.abort()} /> : null}
      {outcome && !busy ? <Told outcome={outcome} /> : null}
    </PanelFrame>
  )
}
