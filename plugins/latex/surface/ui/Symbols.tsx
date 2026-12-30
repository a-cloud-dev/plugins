import { useEffect, useRef, useState } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { putSymbol } from '../editor/inserting.ts'
import { sought, type Symbol } from '../editor/symbols.ts'
import { useAround } from './around.ts'
import { Key } from './Key.tsx'
import { needs } from './needing.ts'

export function Symbols({ onClose, onPut }: { onClose: () => void; onPut: () => void }) {
  const around = useAround()
  const { work, tell } = around
  const say = useWords()
  const field = useRef<HTMLInputElement>(null)
  const [words, setWords] = useState('')
  const { active } = useStore(work.seen)
  useEffect(() => field.current?.focus(), [])
  const groups = sought(words)
  const put = ({ command, needs: name }: Symbol) => {
    const view = work.editor
    if (!view || active === null || view.state.readOnly) return tell(say(['Open a text you may write in first.', 'Öffne zuerst einen Text, in dem du schreiben darfst.']))
    putSymbol(view, command)
    if (name) needs(around, name)
    onPut()
    view.focus()
  }
  return (
    <section className="finder" aria-label={say(['Symbols', 'Symbole'])} onKeyDown={({ key }) => key === 'Escape' && onClose()}>
      <header className="strip">
        <h2>{say(['Symbols', 'Symbole'])}</h2>
        <span className="room" />
        <Key icon="close" words={['Close', 'Schließen']} onPress={onClose} />
      </header>
      <div className="fields">
        <input ref={field} className="ac-field" value={words} placeholder={say(['Search', 'Suchen'])} aria-label={say(['Search a symbol', 'Symbol suchen'])} onChange={({ target }) => setWords(target.value)} />
        <p className="quiet" aria-live="polite">{groups.length === 0 ? say(['No symbol has this name.', 'Kein Symbol heißt so.']) : ''}</p>
      </div>
      <div className="symbols ac-scroll">
        {groups.map(({ name, symbols }) => (
          <section key={name[0]} aria-label={say(name)}>
            <h3>{say(name)}</h3>
            <div>
              {symbols.map((one) => (
                <button key={one.command} type="button" title={one.command} aria-label={one.command.slice(1)} onClick={() => put(one)}>
                  {one.sign}
                </button>
              ))}
            </div>
          </section>
        ))}
      </div>
    </section>
  )
}
