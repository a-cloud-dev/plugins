import { Button, MultiSelectField, Popover, Row } from '@a-cloud/ui'
import { PRIORITIES, useText } from './model.ts'
import type { Config, SummaryCell } from './types.ts'

const FIELDS = ['type', 'assignee', 'priority'] as const
const NOBODY = '-'

export type Chosen = Record<(typeof FIELDS)[number], string[]>

export const NONE: Chosen = { type: [], assignee: [], priority: [] }

export const isNarrowed = (chosen: Chosen): boolean => FIELDS.some((field) => chosen[field].length > 0)

const quoted = (text: string) => `"${text.replaceAll('"', '\\"')}"`

export function fits(chosen: Chosen, { kind, priority, person }: Pick<SummaryCell, 'kind' | 'priority' | 'person'>): boolean {
  const within = (values: string[], value: string) => values.length === 0 || values.includes(value)
  return within(chosen.type, String(kind)) && within(chosen.priority, String(priority)) && within(chosen.assignee, person || NOBODY)
}

export function narrowedQuery(q: string, chosen: Chosen, cells: SummaryCell[], types: Config['types']): string {
  const written: Record<keyof Chosen, (value: string) => string> = {
    type: (value) => quoted(types.find((type) => String(type.id) === value)?.name ?? value),
    assignee: (value) => (value === NOBODY ? 'EMPTY' : quoted(cells.find((cell) => cell.person === value)?.name ?? value)),
    priority: (value) => PRIORITIES.find((entry) => String(entry.value) === value)!.key.split('.').at(-1)!,
  }
  const parts = FIELDS.filter((field) => chosen[field].length > 0).map((field) => `${field} in (${chosen[field].map(written[field]).join(', ')})`)
  return [q, ...parts].join(' AND ')
}

export function SummaryFilter({ cells, types, chosen, onChange }: { cells: SummaryCell[]; types: Config['types']; chosen: Chosen; onChange: (chosen: Chosen) => void }) {
  const t = useText()
  const people = [...new Map(cells.map((cell) => [cell.person || NOBODY, cell.person === '' ? t('prj.unassigned') : (cell.name ?? t('prj.deletedUser'))]))]
  const options = {
    type: types.filter((type) => cells.some((cell) => cell.kind === type.id)).map((type) => ({ value: String(type.id), label: type.name })),
    assignee: people.map(([value, label]) => ({ value, label })),
    priority: PRIORITIES.map(({ value, key }) => ({ value: String(value), label: t(key) })),
  }
  const count = FIELDS.reduce((sum, field) => sum + chosen[field].length, 0)
  return (
    <Row gap={2}>
      <Popover label={count === 0 ? t('prj.board.narrow') : t('prj.board.narrowed', { n: count })}>
        {FIELDS.map((field) => <MultiSelectField key={field} label={t(`prj.field.${field}`)} values={chosen[field]} options={options[field]} onChange={(values) => onChange({ ...chosen, [field]: values })} />)}
      </Popover>
      {count === 0 ? null : <Button variant="text" onPress={() => onChange(NONE)}>{t('prj.board.filterClear')}</Button>}
    </Row>
  )
}
