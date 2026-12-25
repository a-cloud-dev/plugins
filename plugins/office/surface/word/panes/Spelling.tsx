import { useCallback, useEffect, useState } from 'react'
import { useWords } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import { Proof, type Text } from '../../ui/Proof.tsx'
import { Slip, UNKNOWN } from '../../ui/Slip.tsx'
import type { Model } from '../model.ts'

type Issue = { done?: boolean; text?: string; kind?: string; message?: string; suggestions?: string[]; lang?: string }

type Placed = Text & { place: object }

export function Spelling({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const [issue, setIssue] = useState<Issue | null>(null)
  const { session } = model
  const next = useCallback(async () => setIssue((await session.run('review.spelling')) as Issue), [session])
  useEffect(() => void session.speller.teach(true).then(next), [session, next])
  const [texts, setTexts] = useState<readonly Placed[] | null>(null)
  const { revision } = model.state.view
  useEffect(() => void session.ask<Placed[]>('surface.texts').then((list) => setTexts(list ?? [])), [session, revision])
  const show = ({ place, text }: Placed) => session.run('select.range', { anchor: place, focus: { ...place, off: new TextEncoder().encode(text).length } })
  const act = async (id: string, params: Record<string, unknown> = {}) => {
    await session.run(id, params)
    await next()
  }
  return (
    <Pane words={['Spelling', 'Rechtschreibung']} onClose={onClose}>
      {issue?.done && texts?.length ? <Proof texts={texts} onShow={(text) => void show(text)} onMend={({ place }, change) => void session.run('surface.mend', { place, ...change })} /> : null}
      {issue?.done && texts?.length === 0 ? <p>{say(['No more mistakes found.', 'Keine weiteren Fehler gefunden.'])}</p> : null}
      {issue?.text ? (
        <Slip
          word={issue.text}
          about={issue.kind === 'spelling' ? UNKNOWN : ['Please check', 'Bitte prüfen']}
          guesses={(issue.suggestions ?? []).slice(0, 8)}
          onTake={(text) => void act('review.applySuggestion', { text })}
          onSkip={() => void act('caret.right')}
          onIgnore={() => void act('review.ignoreAll')}
          onLearn={() => (model.run({ id: 'ui.learn', params: { word: issue.text }, words: UNKNOWN }), void session.settled().then(next))}
        />
      ) : null}
    </Pane>
  )
}
