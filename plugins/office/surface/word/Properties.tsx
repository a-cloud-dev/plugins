import { ScanSearch } from 'lucide-react'
import { useCallback } from 'react'
import { useWords } from '../core/words.ts'
import { Properties as Shared, type Counts } from '../suite/Properties.tsx'
import { useHost } from '../ui/Control.tsx'
import type { WordSession } from './session.ts'

const COUNTS: Counts = [
  ['pages', ['Pages', 'Seiten']],
  ['words', ['Words', 'Wörter']],
  ['characters', ['Characters', 'Zeichen']],
  ['paragraphs', ['Paragraphs', 'Absätze']],
]

const NAMED = { author: 'creator', comments: 'description' }

export function Properties({ session, readOnly }: { session: WordSession; readOnly: boolean }) {
  const say = useWords()
  const host = useHost()
  const count = useCallback(() => session.ask<Record<string, number>>('review.wordCount'), [session])
  return (
    <>
      <Shared session={session} readOnly={readOnly} counts={COUNTS} named={NAMED} count={count} />
      {readOnly ? null : (
        <section>
          <h3>{say(['Before you hand it on', 'Bevor du es weitergibst'])}</h3>
          <p className="soft">{say(['Finds comments, tracked changes, hidden text and the author, and removes what you choose.', 'Findet Kommentare, nachverfolgte Änderungen, ausgeblendeten Text und den Autor und entfernt, was du auswählst.'])}</p>
          <p className="actions">
            <button type="button" className="ac-button" onClick={() => host.run({ id: 'ui.inspect', words: ['Inspect document', 'Dokument prüfen'] })}>
              <ScanSearch size={18} strokeWidth={1.75} aria-hidden />
              {say(['Inspect document', 'Dokument prüfen'])}
            </button>
          </p>
        </section>
      )}
    </>
  )
}
