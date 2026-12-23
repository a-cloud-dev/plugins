import { useEffect, useRef, useState } from 'react'
import { useWords, type Words } from '../core/words.ts'
import { Dialog } from '../ui/Dialog.tsx'
import { useHost, useSession } from './host.ts'
import { ranges } from './layout.ts'
import type { Layout } from './imposing.ts'
import { printed } from './print.ts'

type Which = 'all' | 'this' | 'some'

const CHOICES: readonly [Which, Words][] = [
  ['all', ['All pages', 'Alle Seiten']],
  ['this', ['This page', 'Diese Seite']],
  ['some', ['Chosen pages', 'Gewählte Seiten']],
]

const LAYOUTS: readonly [Layout, Words][] = [
  ['one', ['One page', 'Eine Seite']],
  ['two', ['Two pages side by side', 'Zwei Seiten nebeneinander']],
  ['four', ['Four pages', 'Vier Seiten']],
  ['booklet', ['Booklet to fold', 'Heft zum Falten']],
]

export function PrintDialog() {
  const host = useHost()
  const say = useWords()
  const count = useSession((state) => state.view.pages.length)
  const [which, setWhich] = useState<Which>('all')
  const [layout, setLayout] = useState<Layout>('one')
  const [text, setText] = useState('')
  const [done, setDone] = useState<number | null>(null)
  const [stop] = useState(() => new AbortController())
  const live = useRef(true)
  const all = Array.from({ length: count }, (_, page) => page)
  const pages = which === 'all' ? all : which === 'this' ? [host.frame.get().page] : ranges(text, count)
  const close = () => host.frame.set({ dialog: null })
  useEffect(
    () => () => {
      live.current = false
      stop.abort()
    },
    [stop],
  )
  const start = async () => {
    if (!pages || done !== null) return
    setDone(0)
    await printed(host, { pages, layout }, setDone, stop.signal)
    if (live.current) close()
  }
  return (
    <Dialog
      words={['Print', 'Drucken']}
      submit={done === null ? ['Print', 'Drucken'] : [`Page ${done} of ${pages?.length ?? 0}`, `Seite ${done} von ${pages?.length ?? 0}`]}
      error={which === 'some' && text && !pages ? say([`Write pages between 1 and ${count}, for example 1-3, 8.`, `Schreib Seiten zwischen 1 und ${count}, zum Beispiel 1-3, 8.`]) : null}
      onClose={close}
      onSubmit={() => void start()}
    >
      <label className="whole">
        <span>{say(['Which pages', 'Welche Seiten'])}</span>
        <select value={which} disabled={done !== null} onChange={(event) => setWhich(event.currentTarget.value as Which)}>
          {CHOICES.map(([value, words]) => (
            <option key={value} value={value}>
              {say(words)}
            </option>
          ))}
        </select>
      </label>
      {which === 'some' ? (
        <label className="whole">
          <span>{say(['Pages, for example 1-3, 8', 'Seiten, zum Beispiel 1-3, 8'])}</span>
          <input value={text} disabled={done !== null} onChange={(event) => setText(event.currentTarget.value)} />
        </label>
      ) : null}
      <label className="whole">
        <span>{say(['On one side of the paper', 'Auf einer Seite des Papiers'])}</span>
        <select value={layout} disabled={done !== null} onChange={(event) => setLayout(event.currentTarget.value as Layout)}>
          {LAYOUTS.map(([value, words]) => (
            <option key={value} value={value}>
              {say(words)}
            </option>
          ))}
        </select>
      </label>
      {layout === 'booklet' ? <p className="whole soft">{say(['Print on both sides and flip on the short edge. Then fold in the middle.', 'Drucke beidseitig und wende über die kurze Seite. Falte dann in der Mitte.'])}</p> : null}
      {done === null ? null : <progress className="whole" max={pages?.length ?? 1} value={done} aria-label={say(['Getting the pages ready', 'Seiten werden vorbereitet'])} />}
    </Dialog>
  )
}
