import { ChevronDown, ChevronUp, Replace as ReplaceIcon, X } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { useWords } from '../core/words.ts'
import { IconButton } from '../ui/Button.tsx'
import { showHit, step, useFinding } from './finding.ts'
import { openPanel, useFrame, useHost, useMay, useSession, type Searching } from './host.ts'
import type { Chosen } from './model.ts'
import { Replacing } from './Replacing.tsx'

const LISTED = 400
const AHEAD = 18

const shortened = (before: string): string => (before.length > AHEAD ? `…${before.slice(-AHEAD).replace(/^\S*\s+(?=\S)/, '')}` : before)

function Results({ search }: { search: Searching }) {
  const host = useHost()
  const say = useWords()
  return (
    <ol>
      {search.hits.slice(0, LISTED).map((hit, at) => (
        <li key={at}>
          <button type="button" aria-current={at === search.at} onClick={() => showHit(host, at)}>
            <span>
              {shortened(hit.before)}
              <mark>{hit.words}</mark>
              {hit.after}
            </span>
            <small>{say([`Page ${hit.page + 1}`, `Seite ${hit.page + 1}`])}</small>
          </button>
        </li>
      ))}
    </ol>
  )
}

function Unread({ page }: { page: number }) {
  const host = useHost()
  const say = useWords()
  const [empty, setEmpty] = useState(false)
  useEffect(() => {
    let gone = false
    const spot = { page, x: 0, y: 0 }
    void host.session.ask<Chosen>({ ask: 'select', from: spot, to: spot, unit: 'page' }).then((chosen) => gone || setEmpty(!chosen?.text.trim()))
    return () => void (gone = true)
  }, [host, page])
  if (!empty) return null
  const read = () => {
    host.frame.set({ search: { ...host.frame.get().search, open: false } })
    openPanel(host, 'scan')
  }
  return (
    <div className="line">
      <p>{say(['This page holds no text. Is it a scan?', 'Auf dieser Seite steht kein Text. Ist sie ein Scan?'])}</p>
      <button type="button" className="filled" onClick={read}>
        {say(['Recognise text', 'Text erkennen'])}
      </button>
    </div>
  )
}

export function Search() {
  const host = useHost()
  const say = useWords()
  const field = useRef<HTMLInputElement>(null)
  const search = useFrame((frame) => frame.search)
  const change = (part: Partial<Searching>) => host.frame.set({ search: { ...search, ...part } })
  useFinding(host, search)
  useEffect(() => void (search.open && field.current?.select()), [search.open])
  const { hits, at, words, running, done } = search
  const pages = useSession((state) => state.view.pages.length)
  const page = useFrame((frame) => frame.page)
  const may = useMay('change')
  if (!search.open) return null
  const count = hits.length > 0 ? `${at + 1} / ${hits.length}` : words && !running && done > 0 ? say(['Nothing found', 'Nichts gefunden']) : ''
  return (
    <section className="search" role="search" aria-label={say(['Search in this file', 'In dieser Datei suchen'])}>
      <div className="line">
        <input
          ref={field}
          type="search"
          autoFocus
          aria-label={say(['Search in this file', 'In dieser Datei suchen'])}
          placeholder={say(['Search', 'Suchen'])}
          value={words}
          onChange={(event) => change({ words: event.currentTarget.value })}
          onKeyDown={(event) => {
            event.stopPropagation()
            if (event.key === 'Enter') step(host, event.shiftKey ? -1 : 1)
            if (event.key === 'Escape') change({ open: false })
          }}
        />
        <output aria-live="polite">{count}</output>
        {running && done > 0 && done < pages ? <progress max={pages} value={done} aria-label={say(['Searching', 'Suche läuft'])} /> : null}
        <IconButton icon={ChevronUp} words={['Previous', 'Voriger Treffer']} keys="Shift+Enter" off={hits.length === 0} onPress={() => step(host, -1)} />
        <IconButton icon={ChevronDown} words={['Next', 'Nächster Treffer']} keys="Enter" off={hits.length === 0} onPress={() => step(host, 1)} />
        <IconButton icon={ReplaceIcon} words={['Replace', 'Ersetzen']} keys="Mod+Shift+H" off={!may} pressed={search.replacing} onPress={() => change({ replacing: !search.replacing })} />
        <IconButton icon={X} words={['Close', 'Schließen']} onPress={() => change({ open: false })} />
      </div>
      <div className="line">
        <label className="check">
          <input type="checkbox" checked={search.exact} onChange={(event) => change({ exact: event.currentTarget.checked })} />
          {say(['Match case', 'Groß/klein beachten'])}
        </label>
        <label className="check">
          <input type="checkbox" checked={search.whole} onChange={(event) => change({ whole: event.currentTarget.checked })} />
          {say(['Whole words', 'Ganze Wörter'])}
        </label>
      </div>
      {search.replacing && may ? <Replacing search={search} /> : null}
      {words.trim() !== '' && !running && hits.length === 0 ? <Unread page={page} /> : null}
      <Results search={search} />
    </section>
  )
}
