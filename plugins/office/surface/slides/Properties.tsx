import { useCallback } from 'react'
import { Properties as Shared, type Counts } from '../suite/Properties.tsx'
import type { SlidesSession } from './session.ts'

const COUNTS: Counts = [
  ['slides', ['Slides', 'Folien']],
  ['hiddenSlides', ['Hidden slides', 'Ausgeblendete Folien']],
  ['sections', ['Sections', 'Abschnitte']],
]

export function Properties({ session, readOnly }: { session: SlidesSession; readOnly: boolean }) {
  const count = useCallback(() => session.ask<Record<string, number>>('file.info'), [session])
  return <Shared session={session} readOnly={readOnly} counts={COUNTS} count={count} />
}
