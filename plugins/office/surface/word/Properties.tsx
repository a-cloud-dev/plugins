import { useCallback } from 'react'
import { Properties as Shared, type Counts } from '../suite/Properties.tsx'
import type { WordSession } from './session.ts'

const COUNTS: Counts = [
  ['pages', ['Pages', 'Seiten']],
  ['words', ['Words', 'Wörter']],
  ['characters', ['Characters', 'Zeichen']],
  ['paragraphs', ['Paragraphs', 'Absätze']],
]

export function Properties({ session, readOnly }: { session: WordSession; readOnly: boolean }) {
  const count = useCallback(() => session.ask<Record<string, number>>('review.wordCount'), [session])
  return <Shared session={session} readOnly={readOnly} counts={COUNTS} count={count} />
}
