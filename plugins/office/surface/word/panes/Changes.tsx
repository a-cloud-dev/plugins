import { Check, X } from 'lucide-react'
import { use, useEffect, useState } from 'react'
import { LocaleContext, useWords, type Words } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import type { Model } from '../model.ts'
import { shownTime } from '../../ui/time.ts'

type Change = { author: string; date: string; kind: string; text: string; start: object; end: object }

const KINDS: Record<string, Words> = {
  insert: ['Inserted', 'Eingefügt'],
  delete: ['Deleted', 'Gelöscht'],
  format: ['Formatted', 'Formatiert'],
  moveFrom: ['Moved from here', 'Von hier verschoben'],
  moveTo: ['Moved here', 'Hierher verschoben'],
}

export function Changes({ model, readOnly, onClose }: { model: Model; readOnly: boolean; onClose: () => void }) {
  const say = useWords()
  const locale = use(LocaleContext)
  const [changes, setChanges] = useState<readonly Change[] | null>(null)
  const { revision } = model.state.view
  useEffect(() => void model.session.ask<Change[]>('review.changes').then((list) => setChanges(list ?? [])), [model.session, revision])
  const go = ({ start, end }: Change) => model.session.run('select.range', { anchor: start, focus: end })
  const decide = async (change: Change, id: string) => {
    await go(change)
    await model.session.run(id)
  }
  return (
    <Pane words={['Changes', 'Überarbeitungen']} onClose={onClose}>
      {changes?.length === 0 ? <p className="soft">{say(['There are no tracked changes.', 'Es gibt keine nachverfolgten Änderungen.'])}</p> : null}
      <ul>
        {changes?.map((change, index) => (
          <li key={index} className={`thread ${change.kind}`}>
            <button type="button" className="jump" onClick={() => void go(change)}>
              <b>{change.author}</b>
              <time dateTime={change.date}>{shownTime(change.date, locale)}</time>
            </button>
            <p>
              <span className="soft">{say(KINDS[change.kind] ?? ['Changed', 'Geändert'])}: </span>
              {change.text.slice(0, 200)}
            </p>
            {readOnly ? null : (
              <footer>
                <button type="button" className="ac-button" onClick={() => void decide(change, 'review.accept')}>
                  <Check size={14} aria-hidden /> {say(['Accept', 'Annehmen'])}
                </button>
                <button type="button" className="ac-button" onClick={() => void decide(change, 'review.reject')}>
                  <X size={14} aria-hidden /> {say(['Reject', 'Ablehnen'])}
                </button>
              </footer>
            )}
          </li>
        ))}
      </ul>
    </Pane>
  )
}
