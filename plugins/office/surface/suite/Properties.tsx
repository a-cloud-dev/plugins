import { useEffect, useState } from 'react'
import type { Session } from '../core/session.ts'
import { useWords, type Words } from '../core/words.ts'

type Held = Readonly<Record<string, string | undefined>>
export type Counts = readonly (readonly [key: string, words: Words])[]
type Props = { session: Session; readOnly: boolean; counts: Counts; fields?: Counts; named?: Readonly<Record<string, string>>; count: () => Promise<Readonly<Record<string, string | number>> | null> }

const FIELDS: Counts = [
  ['title', ['Title', 'Titel']],
  ['subject', ['Subject', 'Betreff']],
  ['author', ['Author', 'Autor']],
  ['keywords', ['Keywords', 'Stichwörter']],
  ['category', ['Category', 'Kategorie']],
  ['comments', ['Comments', 'Kommentare']],
]

const SAME = {}

export function Properties({ session, readOnly, counts, fields = FIELDS, named = SAME, count }: Props) {
  const say = useWords()
  const [held, setHeld] = useState<Held | null>(null)
  const [counted, setCounted] = useState<Awaited<ReturnType<Props['count']>>>(null)
  useEffect(() => {
    void session.ask<Held>('file.properties').then((found) => setHeld({ ...found, ...Object.fromEntries(Object.entries(named).map(([key, name]) => [key, found?.[name]])) }))
    void count().then(setCounted)
  }, [session, count, named])
  if (!held) return null
  return (
    <section>
      <h2>{say(['Info', 'Informationen'])}</h2>
      <dl>
        {counts.map(([key, words]) => (
          <div key={key}>
            <dt>{say(words)}</dt>
            <dd>{counted?.[key]?.toLocaleString(document.documentElement.lang) ?? ''}</dd>
          </div>
        ))}
      </dl>
      <h3>{say(['Properties', 'Eigenschaften'])}</h3>
      {fields.map(([key, words]) => (
        <label key={key}>
          <span>{say(words)}</span>
          <input
            className="ac-field"
            defaultValue={held[key] ?? ''}
            readOnly={readOnly}
            onBlur={(event) => {
              const value = event.currentTarget.value
              if (value === (held[key] ?? '')) return
              setHeld({ ...held, [key]: value })
              void session.run('file.properties', { [key]: value })
            }}
          />
        </label>
      ))}
    </section>
  )
}
