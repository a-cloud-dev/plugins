import { mayWrite } from '../core/given.ts'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { factsOf } from '../editor/scan.ts'
import { useAround } from './around.ts'
import { changeSource, newSource } from './describing.ts'
import { Key } from './Key.tsx'

export function Sources({ onOpen }: { onOpen: () => void }) {
  const around = useAround()
  const { work } = around
  const say = useWords()
  const { active, role, isSuggesting } = useStore(work.seen)
  const entry = work.entry(active)
  const doc = entry && work.text(entry.id)
  if (!entry || !doc) return null
  const { sources } = factsOf(entry.path, doc)
  const mayChange = mayWrite({ role }) && !isSuggesting && entry.kind === 'text'
  return (
    <section className="outline" aria-label={say(['Sources', 'Quellen'])}>
      <header className="strip">
        <h2>{say(['Sources', 'Quellen'])}</h2>
        <span className="room" />
        {mayChange ? <Key icon="plus" words={['New source', 'Neue Quelle']} onPress={() => void newSource(around, entry)} /> : null}
      </header>
      <ul className="ac-scroll">
        {sources.map(({ key, title, author, year, line }) => (
          <li key={`${line}:${key}`}>
            <button type="button" className="name" title={title} onClick={() => (work.go(entry.path, line), onOpen())}>
              <span>{title || key}</span>
              <span className="quiet by">{[author.split(/[,\s]+and\s+|,/)[0], year].filter(Boolean).join(' ')}</span>
            </button>
            {mayChange ? <Key icon="edit" words={[`Edit ${key} in a form`, `${key} im Formular ändern`]} onPress={() => void changeSource(around, entry.id, key)} /> : null}
          </li>
        ))}
        {sources.length === 0 ? <li className="quiet">{say(['Press the plus to describe your first source.', 'Drück das Plus und beschreibe deine erste Quelle.'])}</li> : null}
      </ul>
    </section>
  )
}
