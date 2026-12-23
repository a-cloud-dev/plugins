import { useEffect, useState } from 'react'
import { useWords, type Words } from '../core/words.ts'
import type { WordSession } from './session.ts'

type Held = { title?: string; subject?: string; author?: string; keywords?: string; comments?: string; category?: string }
type Counted = { pages: number; words: number; characters: number; paragraphs: number }

const FIELDS: readonly (readonly [keyof Held, Words])[] = [
  ['title', ['Title', 'Titel']],
  ['subject', ['Subject', 'Betreff']],
  ['author', ['Author', 'Autor']],
  ['keywords', ['Keywords', 'Stichwörter']],
  ['category', ['Category', 'Kategorie']],
  ['comments', ['Comments', 'Kommentare']],
]
const COUNTS: readonly (readonly [keyof Counted, Words])[] = [
  ['pages', ['Pages', 'Seiten']],
  ['words', ['Words', 'Wörter']],
  ['characters', ['Characters', 'Zeichen']],
  ['paragraphs', ['Paragraphs', 'Absätze']],
]

export function Properties({ session, readOnly }: { session: WordSession; readOnly: boolean }) {
  const say = useWords()
  const [held, setHeld] = useState<Held | null>(null)
  const [counted, setCounted] = useState<Counted | null>(null)
  useEffect(() => {
    void session.ask<Held>('file.properties').then((found) => setHeld(found ?? {}))
    void session.ask<Counted>('review.wordCount').then(setCounted)
  }, [session])
  if (!held) return null
  return (
    <section>
      <h2>{say(['Info', 'Informationen'])}</h2>
      <dl>
        {COUNTS.map(([key, words]) => (
          <div key={key}>
            <dt>{say(words)}</dt>
            <dd>{counted?.[key].toLocaleString(document.documentElement.lang) ?? ''}</dd>
          </div>
        ))}
      </dl>
      <h3>{say(['Properties', 'Eigenschaften'])}</h3>
      {FIELDS.map(([key, words]) => (
        <label key={key}>
          <span>{say(words)}</span>
          <input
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
