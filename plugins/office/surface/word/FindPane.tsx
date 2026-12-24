import { ChevronDown, ChevronUp, X } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { useSought } from '../core/sought.ts'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import type { WordSession } from './session.ts'
import { Form } from '../ui/Form.tsx'

type Found = { count: number }
type Props = { session: WordSession; replacing: boolean; readOnly: boolean; onReplacing: (on: boolean) => void; onClose: () => void }

function useFind(session: WordSession) {
  const [text, setText] = useState('')
  const [options, setOptions] = useState({ matchCase: false, wholeWord: false })
  const [count, setCount] = useState<number | null>(null)
  const revision = useStore(session.store, (state) => state.view.revision)
  const query = { text, ...options }
  useSought(setText)
  useEffect(() => {
    if (!text) return setCount(null)
    const timer = setTimeout(() => void session.ask<Found>('edit.find', query).then((found) => setCount(found?.count ?? 0)), 150)
    return () => clearTimeout(timer)
  }, [text, options, session, revision])
  const next = (back: boolean) => (text ? session.run(back ? 'edit.findPrevious' : 'edit.findNext', query) : undefined)
  return { text, setText, options, setOptions, count, setCount, query, next }
}

export function FindPane({ session, replacing, readOnly, onReplacing, onClose }: Props) {
  const say = useWords()
  const field = useRef<HTMLInputElement>(null)
  const { text, setText, options, setOptions, count, setCount, query, next } = useFind(session)
  const [replacement, setReplacement] = useState('')
  useEffect(() => field.current?.focus(), [replacing])
  const [replaced, setReplaced] = useState<number | null>(null)
  useEffect(() => setReplaced(null), [text, replacement])
  const replace = async (all: boolean) => {
    const done = (await session.run(all ? 'edit.replaceAll' : 'edit.replace', { ...query, with: replacement })) as { replaced?: number } | null
    if (all) await session.run('select.collapse')
    if (all) setReplaced(done?.replaced ?? 0)
    setCount((await session.ask<Found>('edit.find', query))?.count ?? 0)
  }
  return (
    <aside className="pane" aria-label={say(['Find and replace', 'Suchen und Ersetzen'])} onKeyDown={(event) => event.key === 'Escape' && onClose()}>
      <header>
        <h2>{replacing ? say(['Find and replace', 'Suchen und Ersetzen']) : say(['Find', 'Suchen'])}</h2>
        <button type="button" className="control small" aria-label={say(['Close', 'Schließen'])} onClick={onClose}>
          <X size={16} aria-hidden />
        </button>
      </header>
      <Form
        onSend={() => {
          void next(false)
        }}
      >
        <label>
          <span>{say(['Find', 'Suchen nach'])}</span>
          <input ref={field} type="search" value={text} onChange={(event) => setText(event.currentTarget.value)} />
        </label>
        <div className="line">
          <output>{replaced !== null ? say([`${replaced} replaced`, `${replaced} ersetzt`]) : count === null ? '' : say([`${count} found`, `${count} gefunden`])}</output>
          <button type="button" className="control small" aria-label={say(['Previous', 'Vorheriger Treffer'])} disabled={!count} onClick={() => void next(true)}>
            <ChevronUp size={16} aria-hidden />
          </button>
          <button type="submit" className="control small" aria-label={say(['Next', 'Nächster Treffer'])} disabled={!text || count === 0}>
            <ChevronDown size={16} aria-hidden />
          </button>
        </div>
        {(['matchCase', 'wholeWord'] as const).map((key) => (
          <label key={key} className="check">
            <input type="checkbox" checked={options[key]} onChange={(event) => setOptions({ ...options, [key]: event.currentTarget.checked })} />
            <span>{key === 'matchCase' ? say(['Match case', 'Groß-/Kleinschreibung beachten']) : say(['Whole words only', 'Nur ganzes Wort'])}</span>
          </label>
        ))}
      </Form>
      {readOnly ? null : replacing ? (
        <div className="replace">
          <label>
            <span>{say(['Replace with', 'Ersetzen durch'])}</span>
            <input value={replacement} onChange={(event) => setReplacement(event.currentTarget.value)} />
          </label>
          <div className="line">
            <button type="button" disabled={!count} onClick={() => void replace(false)}>
              {say(['Replace', 'Ersetzen'])}
            </button>
            <button type="button" disabled={!count} onClick={() => void replace(true)}>
              {say(['Replace all', 'Alle ersetzen'])}
            </button>
          </div>
        </div>
      ) : (
        <button type="button" className="link" onClick={() => onReplacing(true)}>
          {say(['Replace…', 'Ersetzen …'])}
        </button>
      )}
    </aside>
  )
}
