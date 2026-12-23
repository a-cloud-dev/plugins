import { useCallback } from 'react'
import { Properties as Shared, type Counts } from '../suite/Properties.tsx'
import type { SheetSession } from './session.ts'

const COUNTS: Counts = [
  ['sheets', ['Sheets', 'Blätter']],
  ['cellsWithData', ['Cells with data', 'Zellen mit Daten']],
  ['tables', ['Tables', 'Tabellen']],
  ['charts', ['Charts', 'Diagramme']],
]

const FIELDS: Counts = [
  ['title', ['Title', 'Titel']],
  ['subject', ['Subject', 'Betreff']],
  ['author', ['Author', 'Autor']],
  ['company', ['Company', 'Firma']],
  ['keywords', ['Keywords', 'Stichwörter']],
  ['description', ['Description', 'Beschreibung']],
]

export function Properties({ session, readOnly }: { session: SheetSession; readOnly: boolean }) {
  const count = useCallback(() => session.ask<{ workbook: Record<string, number> }>('review.workbookStatistics').then((held) => held?.workbook ?? null), [session])
  return <Shared session={session} readOnly={readOnly} counts={COUNTS} fields={FIELDS} count={count} />
}
