import { Button, List, Checkbox, Row, Select, Stack, Table, Text, useFormat, useLocale, useMemo, useNarrow, useState, useT } from '@a-cloud/ui'
import type { Chart, Seat } from '../shared/chart.ts'
import { SeatLine } from './Walk.tsx'
import { EVERYTHING, passes, useFilter, WITHOUT } from '../shared/filter.ts'

type Props = { chart: Chart; at: number | null; typed: string; found: Seat[]; onOpen: (seat: number) => void }

const PAGE = 100
const CHOICES = 498

const VALUES: Record<string, (seat: Seat) => string> = {
  name: (seat) => seat.label,
  title: (seat) => (seat.people.length === 0 ? '' : seat.title),
  department: (seat) => seat.department,
  place: (seat) => seat.place,
  lead: (seat) => seat.lead?.label ?? '',
}

function useChoices(chart: Chart, of: (seat: Seat) => string) {
  const locale = useLocale()
  return useMemo(() => [...new Set(chart.seats.map(of))].filter(Boolean).sort(new Intl.Collator(locale, { numeric: true }).compare).slice(0, CHOICES), [chart, locale])
}

export function People({ chart, at, typed, found, onOpen }: Props) {
  const t = useT()
  const { many } = useFormat()
  const isPhone = useNarrow()
  const locale = useLocale()
  const [filter, setFilter] = useFilter()
  const [sort, setSort] = useState({ column: '', descending: false })
  const [page, setPage] = useState(0)
  const departments = useChoices(chart, (seat) => seat.department)
  const places = useChoices(chart, (seat) => seat.place)
  const isSearched = typed.trim() !== ''
  const shown = useMemo(() => {
    const all = (isSearched ? found : chart.seats).filter((seat) => passes(seat, filter))
    if (sort.column === '' && isSearched) return all
    const order = new Intl.Collator(locale, { numeric: true })
    const value = VALUES[sort.column || 'name'] ?? ((seat: Seat) => seat.label)
    all.sort((one, other) => order.compare(value(one), value(other)))
    return sort.descending ? all.reverse() : all
  }, [chart, found, isSearched, filter, sort, locale])
  const first = page * PAGE < shown.length ? page * PAGE : 0
  const narrow = (changes: Partial<typeof filter>) => {
    setPage(0)
    setFilter({ ...filter, ...changes })
  }
  const columns = [
    { key: 'name', title: t('name'), grow: true, sortable: true },
    { key: 'title', title: t('title'), grow: 'small' as const, sortable: true },
    { key: 'department', title: t('department'), grow: 'small' as const, sortable: true, hideOnNarrow: true },
    { key: 'place', title: t('place'), sortable: true, hideOnNarrow: true },
    { key: 'lead', title: t('lead'), sortable: true, hideOnNarrow: true, grow: 'small' as const },
  ]
  const rows = shown.slice(first, first + PAGE).map((seat) => ({
    id: String(seat.id),
    cells: [seat.label, seat.people.length === 0 ? { kind: 'tag' as const, label: t('open'), signal: 'amber' as const } : seat.title, seat.department, seat.place, seat.lead?.label ?? ''],
  }))
  const paging = shown.length > PAGE ? { from: first + 1, to: Math.min(shown.length, first + PAGE), total: shown.length } : undefined
  const turn = (to: 'previous' | 'next') => setPage(Math.max(0, first / PAGE + (to === 'next' ? 1 : -1)))
  const isNarrowed = filter.department !== '' || filter.place !== '' || filter.open
  const options = (none: string, all: string[]) => [{ value: '', label: none }, ...all.map((value) => ({ value, label: value }))]
  return (
    <Stack gap={3}>
      <Row gap={2} wrap cross="center">
        <Select label={t('department')} compact search value={filter.department} options={[...options(t('filter.departments'), departments), { value: WITHOUT, label: t('department.none') }]} onChange={(department) => narrow({ department })} />
        {places.length > 0 ? <Select label={t('place')} compact search value={filter.place} options={options(t('filter.places'), places)} onChange={(place) => narrow({ place })} /> : null}
        <Checkbox label={t('filter.open')} checked={filter.open} onChange={(open) => narrow({ open })} />
        {isNarrowed ? <Button onPress={() => narrow(EVERYTHING)}>{t('filter.clear')}</Button> : null}
        <Text tone="muted" size="small">{many('positions', shown.length)}</Text>
      </Row>
      {isPhone ? (
        <List label={t('nav.people')} empty={t('people.nothing')} page={paging} onPage={turn}>
          {shown.slice(first, first + PAGE).map((seat) => (
            <SeatLine key={seat.id} seat={seat} onPress={() => onOpen(seat.id)} />
          ))}
        </List>
      ) : (
        <Table
          label={t('nav.people')}
          columns={columns}
          rows={rows}
          empty={t('people.nothing')}
          current={at === null ? undefined : String(at)}
          sort={sort.column === '' ? undefined : sort}
          page={paging}
          onPage={turn}
          onSort={setSort}
          onPress={(id) => onOpen(Number(id))}
        />
      )}
    </Stack>
  )
}
