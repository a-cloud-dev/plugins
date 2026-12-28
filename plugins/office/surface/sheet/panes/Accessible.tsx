import { useEffect, useState } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import type { Model } from '../model.ts'
import type { ObjectKind } from '../types.ts'

type Issue = { issue: string; sheet: string; count?: number; place?: string; kind?: ObjectKind; id?: number }

const ISSUES: Readonly<Record<string, readonly [Words, Words]>> = {
  'Missing alternative text': [['No alt text', 'Kein Alternativtext'], ['Describe the object or mark it as decoration.', 'Beschreibe das Objekt oder markiere es als Dekoration.']],
  'Merged cells': [['Merged cells', 'Verbundene Zellen'], ['Simple rows and columns are easier to follow.', 'Einfache Zeilen und Spalten sind leichter zu verfolgen.']],
  'Default sheet name': [['Sheet without a name of its own', 'Blatt ohne eigenen Namen'], ['A name says what the sheet holds.', 'Ein Name sagt, was auf dem Blatt steht.']],
}
const KINDS: Readonly<Record<ObjectKind, Words>> = { chart: ['Chart', 'Diagramm'], image: ['Picture', 'Bild'], shape: ['Shape', 'Form'] }

export function Accessible({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const { session, state } = model
  const { revision } = state.view
  const [issues, setIssues] = useState<readonly Issue[] | null>(null)
  useEffect(() => {
    const wait = setTimeout(() => void session.ask<Issue[]>('review.checkAccessibility').then((found) => setIssues(found ?? [])), 200)
    return () => clearTimeout(wait)
  }, [session, revision])
  const go = async ({ place, kind, id }: Issue) => {
    if (place) await session.run('edit.goTo', { reference: place })
    if (!kind || id === undefined) return
    session.choose({ kind, id })
    model.change({ pane: 'altText' })
  }
  return (
    <Pane words={['Accessibility', 'Barrierefreiheit']} onClose={onClose}>
      {issues?.length === 0 ? <p className="soft">{say(['Nothing found that makes the workbook hard to read.', 'Nichts gefunden, was das Lesen erschwert.'])}</p> : null}
      <ul className="choices advice">
        {issues?.map((found, at) => {
          const [words, advice] = ISSUES[found.issue] ?? ([[found.issue, found.issue], ['', '']] as const)
          const what = found.kind ? say(KINDS[found.kind]) : found.count && found.count > 1 ? `${found.count}×` : ''
          return (
            <li key={at}>
              <button type="button" className="entry" onClick={() => void go(found)}>
                <b>{say(words)}</b>
                <span>{[what, found.sheet].filter(Boolean).join(' · ')}</span>
                <small>{say(advice)}</small>
              </button>
            </li>
          )
        })}
      </ul>
    </Pane>
  )
}
