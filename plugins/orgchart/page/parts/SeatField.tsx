import { PeopleField, useState, useT } from '@a-cloud/ui'
import { search, type Chart, type Seat } from '../shared/chart.ts'
import { wordsOf } from './Walk.tsx'

type Props = { label: string; chart: Chart; value: number; onChange: (seat: number) => void; without?: (seat: Seat) => boolean; hint?: string | undefined; error?: string | undefined; autoFocus?: boolean }

const OFFERED = 12

export function SeatField({ label, chart, value, onChange, without = () => false, hint, error, autoFocus = false }: Props) {
  const t = useT()
  const [query, setQuery] = useState<string>()
  const personOf = (seat: Seat) => ({ id: String(seat.id), title: seat.label, description: wordsOf(seat, t('open')) })
  const chosen = chart.byId.get(value)
  const all = query === undefined ? [] : query.trim() === '' ? chart.seats.filter((seat) => seat.depth < 2) : search(chart.seats, query)
  const people = all.filter((seat) => !without(seat)).slice(0, OFFERED).map(personOf)
  return (
    <PeopleField
      label={label}
      value={chosen ? [personOf(chosen)] : []}
      most={1}
      suggestedOnly
      hint={hint}
      error={error}
      autoFocus={autoFocus}
      placeholder={t('seat.search')}
      found={query === undefined ? undefined : { query, people }}
      onSearch={setQuery}
      onChange={(next) => {
        const last = next.filter((one) => !one.invalid && !one.typed).at(-1)
        onChange(last ? Number(last.id) : 0)
      }}
    />
  )
}
