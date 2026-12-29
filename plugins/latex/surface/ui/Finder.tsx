import { useDeferredValue, useEffect, useRef, useState } from 'react'
import { mayWrite } from '../core/given.ts'
import { useStore } from '../core/store.ts'
import { useWords, type Words } from '../core/words.ts'
import { hitsIn, MOST_HITS, replaceAll, type Hit, type Wanted } from '../editor/finding.ts'
import { useAround } from './around.ts'
import { Key } from './Key.tsx'

type Props = { given: string; onClose: () => void; onOpen: () => void }

const OPTIONS = [
  { key: 'caseSensitive', words: ['Match case', 'Groß/klein'] },
  { key: 'wholeWord', words: ['Whole words', 'Ganze Wörter'] },
  { key: 'regexp', words: ['Pattern', 'Muster'] },
] as const satisfies { key: keyof Wanted; words: Words }[]

function Found({ hits, onPress }: { hits: readonly Hit[]; onPress: (hit: Hit) => void }) {
  return (
    <ul className="hits ac-scroll">
      {hits.map((hit, at) => (
        <li key={at}>
          {hits[at - 1]?.path === hit.path ? null : <h3>{hit.path}</h3>}
          <button type="button" className="hit" onClick={() => onPress(hit)}>
            <span className="number">{hit.line}</span>
            <span className="words">
              {hit.before.trimStart()}
              <mark>{hit.words}</mark>
              {hit.after}
            </span>
          </button>
        </li>
      ))}
    </ul>
  )
}

export function Finder({ given, onClose, onOpen }: Props) {
  const { work, tell } = useAround()
  const say = useWords()
  const { role, turn } = useStore(work.seen)
  const field = useRef<HTMLInputElement>(null)
  const [wanted, setWanted] = useState<Wanted>({ search: given, caseSensitive: false, regexp: false, wholeWord: false })
  const [replace, setReplace] = useState('')
  useEffect(() => {
    setWanted((before) => ({ ...before, search: given || before.search }))
    field.current?.focus()
  }, [given])
  const late = useDeferredValue(wanted)
  void turn
  const hits = hitsIn(work, late)
  const count = hits.length >= MOST_HITS ? `${MOST_HITS}+` : String(hits.length)
  const change = () => {
    const done = replaceAll(work, wanted, replace)
    tell(say([`${done} replaced`, `${done} ersetzt`]))
  }
  return (
    <section className="finder" aria-label={say(['Search in all files', 'In allen Dateien suchen'])} onKeyDown={({ key }) => key === 'Escape' && onClose()}>
      <header className="strip">
        <h2>{say(['Search in all files', 'In allen Dateien suchen'])}</h2>
        <span className="room" />
        <Key icon="close" words={['Close', 'Schließen']} onPress={onClose} />
      </header>
      <div className="fields">
        <input ref={field} className="ac-field" value={wanted.search} placeholder={say(['Search', 'Suchen'])} aria-label={say(['Search', 'Suchen'])} onChange={({ target }) => setWanted({ ...wanted, search: target.value })} />
        <div className="options">
          {OPTIONS.map(({ key, words }) => (
            <button key={key} type="button" className="ac-chip" aria-pressed={wanted[key]} onClick={() => setWanted({ ...wanted, [key]: !wanted[key] })}>
              {say(words)}
            </button>
          ))}
        </div>
        {mayWrite({ role }) ? (
          <div className="replacing">
            <input className="ac-field" value={replace} placeholder={say(['Replace with', 'Ersetzen durch'])} aria-label={say(['Replace with', 'Ersetzen durch'])} onChange={({ target }) => setReplace(target.value)} />
            <button type="button" className="ac-button" disabled={hits.length === 0} onClick={change}>
              {say(['Replace all', 'Alle ersetzen'])}
            </button>
          </div>
        ) : null}
        <p className="quiet" aria-live="polite">{late.search ? say([`${count} found`, `${count} gefunden`]) : ''}</p>
      </div>
      <Found hits={hits} onPress={({ path, line, words }) => (work.go(path, line, words), onOpen())} />
    </section>
  )
}
