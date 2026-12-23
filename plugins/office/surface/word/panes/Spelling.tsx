import { useCallback, useEffect, useState } from 'react'
import { useWords } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import type { Model } from '../model.ts'

type Issue = { done?: boolean; text?: string; kind?: string; message?: string; suggestions?: string[]; lang?: string }

export function Spelling({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const [issue, setIssue] = useState<Issue | null>(null)
  const { session } = model
  const next = useCallback(async () => setIssue((await session.run('review.spelling')) as Issue), [session])
  useEffect(() => void next(), [next])
  const act = async (id: string, params: Record<string, unknown> = {}) => {
    await session.run(id, params)
    await next()
  }
  return (
    <Pane words={['Spelling', 'Rechtschreibung']} onClose={onClose}>
      {issue?.done ? <p>{say(['No more mistakes found.', 'Keine weiteren Fehler gefunden.'])}</p> : null}
      {issue?.text ? (
        <>
          <p>
            <span className="soft">{issue.kind === 'spelling' ? say(['Not in the dictionary', 'Nicht im Wörterbuch']) : say(['Please check', 'Bitte prüfen'])}</span>
            <br />
            <b className="wrong">{issue.text}</b>
          </p>
          <ul className="choices">
            {(issue.suggestions ?? []).slice(0, 8).map((text) => (
              <li key={text}>
                <button type="button" className="entry" onClick={() => void act('review.applySuggestion', { text })}>
                  <span>{text}</span>
                </button>
              </li>
            ))}
          </ul>
          <div className="line">
            <button type="button" onClick={() => void act('caret.right')}>
              {say(['Skip', 'Überspringen'])}
            </button>
            <button type="button" onClick={() => void act('review.ignoreAll')}>
              {say(['Ignore all', 'Alle ignorieren'])}
            </button>
            <button type="button" onClick={() => void act('review.addToDictionary', { word: issue.text })}>
              {say(['Add', 'Hinzufügen'])}
            </button>
          </div>
        </>
      ) : null}
    </Pane>
  )
}
