import { Table, useFormat, useLocale, useMemo, useState, useT, useVisit } from '@a-cloud/ui'
import { departmentsOf, type Chart } from '../shared/chart.ts'
import type { Frame } from '../shared/types.ts'
import { useFilter } from '../shared/filter.ts'
import { boardPath } from '../shared/types.ts'

const SHOWN = 1000

export function Departments({ chart, frame }: { chart: Chart; frame: Frame }) {
  const t = useT()
  const { count } = useFormat()
  const visit = useVisit()
  const locale = useLocale()
  const [, setFilter] = useFilter()
  const [sort, setSort] = useState({ column: 'name', descending: false })
  const found = useMemo(() => departmentsOf(chart, locale), [chart, locale])
  const sorted = useMemo(() => {
    const values = { name: () => 0, people: (one: (typeof found)[number]) => one.count, open: (one: (typeof found)[number]) => one.open }
    const value = sort.column === 'people' ? values.people : sort.column === 'open' ? values.open : values.name
    const all = [...found].sort((one, other) => value(one) - value(other))
    return sort.descending ? all.reverse() : all
  }, [found, sort])
  const columns = [
    { key: 'name', title: t('department'), grow: true, sortable: true },
    { key: 'lead', title: t('lead'), grow: 'small' as const },
    { key: 'within', title: t('department.within'), hideOnNarrow: true, grow: 'small' as const },
    { key: 'people', title: t('department.people'), align: 'end' as const, sortable: true },
    { key: 'open', title: t('department.open'), align: 'end' as const, sortable: true, hideOnNarrow: true },
  ]
  const rows = sorted.slice(0, SHOWN).map((one) => ({
    id: one.name === '' ? '-' : `d${one.name}`,
    cells: [one.name || t('department.none'), one.leads ? { text: one.leads.label, below: one.leads.people.length === 0 ? t('open') : one.leads.title } : '', one.within, count(one.count), one.open === 0 ? '' : count(one.open)],
  }))
  const press = (id: string) => {
    setFilter({ department: id === '-' ? ' ' : id.slice(1), place: '', open: false })
    void visit('get', boardPath(frame.id, 'people'))
  }
  return <Table label={t('nav.departments')} columns={columns} rows={rows} sort={sort} onSort={setSort} onPress={press} />
}
