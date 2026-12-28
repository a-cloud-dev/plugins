import { Plus, X } from 'lucide-react'
import { useEffect, useState } from 'react'
import type { Params, Session } from '../core/session.ts'
import { useWords } from '../core/words.ts'
import { Form } from '../ui/Form.tsx'
import type { Entry, Options } from './options.ts'
import { OwnWords } from './OwnWords.tsx'
import type { Vocabulary } from './vocabulary.ts'

type Change = (made: Promise<Params | null>) => void

function Entries({ options, session, entries, change }: { options: Options; session: Session; entries: readonly Entry[]; change: Change }) {
  const say = useWords()
  const [from, setFrom] = useState('')
  const [to, setTo] = useState('')
  const wanted = from.trim().toLowerCase()
  const shown = entries.filter((entry) => entry.from.toLowerCase().startsWith(wanted))
  return (
    <Form
      onSend={() => {
        if (!from.trim() || !to.trim()) return
        change(options.add(session, { from: from.trim(), to: to.trim() }))
        setFrom('')
        setTo('')
      }}
    >
      <h3>{say(['Replace while typing', 'Während der Eingabe ersetzen'])}</h3>
      <div className="swap new">
        <input className="ac-field" value={from} aria-label={say(['Replace', 'Ersetzen'])} placeholder={say(['Replace', 'Ersetzen'])} onChange={(event) => setFrom(event.currentTarget.value)} />
        <input className="ac-field" value={to} aria-label={say(['With', 'Durch'])} placeholder={say(['With', 'Durch'])} onChange={(event) => setTo(event.currentTarget.value)} />
        <button type="submit" className="ac-icon-button" title={say(['Add', 'Hinzufügen'])} aria-label={say(['Add', 'Hinzufügen'])} disabled={!from.trim() || !to.trim()}>
          <Plus size={16} aria-hidden />
        </button>
      </div>
      <ul className="swaps">
        {shown.map((entry) => (
          <li key={entry.from} className="swap">
            <span>{entry.from}</span>
            <span>{entry.to}</span>
            <button type="button" className="ac-icon-button" title={say(['Remove', 'Entfernen'])} aria-label={say([`Remove ${entry.from}`, `${entry.from} entfernen`])} onClick={() => change(options.remove(session, entry.from))}>
              <X size={14} aria-hidden />
            </button>
          </li>
        ))}
      </ul>
    </Form>
  )
}

function Correcting({ options, session }: { options: Options; session: Session }) {
  const say = useWords()
  const [held, setHeld] = useState<Params | null>(null)
  useEffect(() => void options.read(session).then(setHeld), [options, session])
  if (!held) return null
  const change: Change = (made) => void made.then((answer) => answer && setHeld(answer))
  const { groups, entries } = options.correcting
  return (
    <>
      {groups.map(([words, items]) => (
        <fieldset key={words[0]}>
          <legend>{say(words)}</legend>
          {items.map(([key, name]) => (
            <label key={key} className="switch">
              <input type="checkbox" className="ac-checkbox" checked={held[key] === true} onChange={({ currentTarget: { checked } }) => {
                  setHeld({ ...held, [key]: checked })
                  change(options.switch(session, key, checked))
                }} />
              {say(name)}
            </label>
          ))}
        </fieldset>
      ))}
      <Entries options={options} session={session} entries={entries(held)} change={change} />
    </>
  )
}

export function OptionsPage({ options, vocabulary, session }: { options: Options | null; vocabulary: Vocabulary; session: Session }) {
  const say = useWords()
  return (
    <section className="options">
      <h2>{say(['Options', 'Optionen'])}</h2>
      <p className="soft">{say(['These settings are yours and hold for every file you open.', 'Diese Einstellungen gehören dir und gelten für jede Datei, die du öffnest.'])}</p>
      {options ? <Correcting options={options} session={session} /> : null}
      <OwnWords vocabulary={vocabulary} session={session} />
    </section>
  )
}
