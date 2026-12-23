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

export function narrowedQuery(q: string, chosen: Chosen, labels: string[], cells: SummaryCell[], types: Config['types']): string {
  const written: Record<keyof Chosen, (value: string) => string> = {
    type: (value) => quoted(types.find((type) => String(type.id) === value)?.name ?? value),
    assignee: (value) => (value === NOBODY ? 'EMPTY' : quoted(cells.find((cell) => cell.person === value)?.name ?? value)),
    priority: (value) => PRIORITIES.find((entry) => String(entry.value) === value)!.key.split('.').at(-1)!,
  }
  const parts = FIELDS.filter((field) => chosen[field].length > 0).map((field) => `${field} in (${chosen[field].map(written[field]).join(', ')})`)
  const labelled = labels.length === 0 ? [] : [`labels in (${labels.map(quoted).join(', ')})`]
  return [q, ...parts, ...labelled].join(' AND ')
}

type FilterProps = { cells: SummaryCell[]; types: Config['types']; chosen: Chosen; labels: { all: string[]; chosen: string[] }; onChange: (chosen: Chosen) => void; onLabels: (labels: string[]) => void }

export function SummaryFilter({ cells, types, chosen, labels, onChange, onLabels }: FilterProps) {
  const t = useText()
  const people = [...new Map(cells.map((cell) => [cell.person || NOBODY, cell.person === '' ? t('prj.unassigned') : (cell.name ?? t('prj.deletedUser'))]))]
  const options = {
    type: types.filter((type) => cells.some((cell) => cell.kind === type.id)).map((type) => ({ value: String(type.id), label: type.name })),
    assignee: people.map(([value, label]) => ({ value, label })),
    priority: PRIORITIES.map(({ value, key }) => ({ value: String(value), label: t(key) })),
  }
  const count = FIELDS.reduce((sum, field) => sum + chosen[field].length, labels.chosen.length)
  const clear = () => {
    onChange(NONE)
    if (labels.chosen.length > 0) onLabels([])
  }
  return (
    <Row gap={2}>
      <Popover label={count === 0 ? t('prj.board.narrow') : t('prj.board.narrowed', { n: count })}>
        {FIELDS.map((field) => <MultiSelectField key={field} label={t(`prj.field.${field}`)} values={chosen[field]} options={options[field]} onChange={(values) => onChange({ ...chosen, [field]: values })} />)}
        {labels.all.length === 0 && labels.chosen.length === 0 ? null : <MultiSelectField label={t('prj.field.labels')} values={labels.chosen} options={[...new Set([...labels.all, ...labels.chosen])].map((label) => ({ value: label, label }))} onChange={onLabels} />}
      </Popover>
      {count === 0 ? null : <Button variant="text" onPress={clear}>{t('prj.board.filterClear')}</Button>}
    </Row>
  )
}
