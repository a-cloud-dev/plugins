import { X } from 'lucide-react'
import type { Session } from '../core/session.ts'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import type { Vocabulary } from './vocabulary.ts'

export function OwnWords({ vocabulary, session }: { vocabulary: Vocabulary; session: Session }) {
  const say = useWords()
  const { words } = useStore(vocabulary.store, (held) => held)
  return (
    <section className="own-words">
      <h3>{say(['Your dictionary', 'Dein Wörterbuch'])}</h3>
      {words.length ? (
        <ul className="swaps">
          {words.map((word) => (
            <li key={word} className="swap">
              <span>{word}</span>
              <i />
              <button type="button" className="ac-icon-button" title={say(['Remove', 'Entfernen'])} aria-label={say([`Remove ${word}`, `${word} entfernen`])} onClick={() => void vocabulary.remove(session, word)}>
                <X size={14} aria-hidden />
              </button>
            </li>
          ))}
        </ul>
      ) : (
        <p className="soft">{say(['Words you add while checking the spelling stand here. They hold in documents, spreadsheets and presentations.', 'Hier stehen Wörter, die du beim Prüfen der Rechtschreibung hinzufügst. Sie gelten in Dokumenten, Tabellen und Präsentationen.'])}</p>
      )}
    </section>
  )
}
