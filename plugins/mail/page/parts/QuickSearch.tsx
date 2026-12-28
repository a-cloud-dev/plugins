import { Menu, ToggleChip, useT } from '@a-cloud/ui'
import { mailPath } from '../shared/paths.ts'
import { hasTerm, replaced, toggled, valueOf } from '../shared/query.ts'
import type { Row } from '../shared/types.ts'
import { useGoing } from '../shared/visit.ts'

const TERMS = [
  { term: 'has:attachment', words: 'search.files' },
  { term: 'is:unread', words: 'unread' },
] as const
const SENDER = ['from', 'von']
const SPAN = ['newer_than', 'after', 'before']
const SPANS = ['7d', '1m', '6m', '1y']
const MOST = 12
const ALL = 'all'
const DATES = 'dates'

function Senders({ query, rows, find }: { query: string; rows: Row[]; find: (query: string) => void }) {
  const t = useT()
  const chosen = valueOf(query, SENDER)
  const names = [...new Set(rows.flatMap((row) => (row.to ? [] : row.people)).filter(Boolean))].filter((name, _at, all) => !all.some((other) => other.startsWith(`${name} `))).slice(0, MOST)
  const items = [
    ...(chosen === '' ? [] : [{ id: ALL, label: t('search.from.all') }]),
    ...names.map((name, at) => ({ id: String(at), label: name.slice(0, 200) })),
  ]
  if (items.length === 0) return null
  return <Menu label={chosen === '' ? t('from') : `${t('from')}: ${chosen}`.slice(0, 200)} items={items} onChoose={(id) => find(replaced(query, SENDER, id === ALL ? '' : (names[Number(id)] ?? '')))} />
}

function Times({ query, find, onDates }: { query: string; find: (query: string) => void; onDates: (query: string) => void }) {
  const t = useT()
  const chosen = valueOf(query, ['newer_than'])
  const isDated = valueOf(query, ['after', 'before']) !== ''
  const items = [ALL, ...SPANS, DATES].map((id) => ({ id, label: id === ALL ? t('search.time') : t(`search.time.${id}`), ...(id === DATES && { separator: true }) }))
  const choose = (id: string) => (id === DATES ? onDates(replaced(query, ['newer_than'], '')) : find(replaced(query, SPAN, id === ALL ? '' : id)))
  const label = isDated ? 'search.dates' : SPANS.includes(chosen) ? `search.time.${chosen}` : 'search.time'
  return <Menu label={t(label)} items={items} onChoose={choose} />
}

export function QuickSearch({ query, rows, onDates }: { query: string; rows: Row[]; onDates: (query: string) => void }) {
  const t = useT()
  const visit = useGoing()
  const find = (next: string) => void visit('get', mailPath({ place: 'inbox', query: next, unread: false }))
  return (
    <>
      <Senders query={query} rows={rows} find={find} />
      <Times query={query} find={find} onDates={onDates} />
      {TERMS.map(({ term, words }) => (
        <ToggleChip key={term} label={t(words)} pressed={hasTerm(query, term)} onChange={() => find(toggled(query, term))} />
      ))}
    </>
  )
}
