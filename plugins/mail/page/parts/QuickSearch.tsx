import { ToggleChip, useT, useVisit } from '@a-cloud/ui'
import { mailPath } from '../shared/paths.ts'
import { hasTerm, toggled } from '../shared/query.ts'

const TERMS = [
  { term: 'has:attachment', words: 'search.files' },
  { term: 'is:unread', words: 'unread' },
  { term: 'newer_than:7d', words: 'search.week' },
] as const

export function QuickSearch({ query }: { query: string }) {
  const t = useT()
  const visit = useVisit()
  return (
    <>
      {TERMS.map(({ term, words }) => (
        <ToggleChip key={term} label={t(words)} pressed={hasTerm(query, term)} onChange={() => void visit('get', mailPath({ place: 'inbox', query: toggled(query, term), unread: false }))} />
      ))}
    </>
  )
}
