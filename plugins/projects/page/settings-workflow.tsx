import { Button, IconButton, MultiSelectField, Properties, Property, Row, Section, Select, Stack, TextField, useState } from '@a-cloud/ui'
import { statusSignal, useText } from './model.ts'
import { AddName } from './settings-parts.tsx'
import type { SettingsProps } from './settings.tsx'
import type { Column } from './types.ts'

const CATEGORIES = ['todo', 'progress', 'done'] as const
const MOST_COLUMNS = 20

export function Statuses({ config, change }: SettingsProps) {
  const t = useText()
  const [category, setCategory] = useState('todo')
  const categories = CATEGORIES.map((id) => ({ value: id, label: t(`prj.cat.${id}`) }))
  return (
    <Section title={t('prj.settings.statuses')} hint={t('prj.settings.statusesHint')}>
      <Stack gap={2}>
        {config.statuses.map((status) => (
          <Row key={status.id} gap={2}>
            <TextField label={`${t('prj.field.status')}: ${status.name}`} maxLength={60} value={status.name} onCommit={(name) => { if (name.trim() !== '' && name !== status.name) void change({ action: 'renameStatus', id: status.id, name, category: status.category }) }} />
            <Select compact label={`${t('prj.settings.category')}: ${status.name}`} value={status.category} options={categories} onChange={(next) => void change({ action: 'renameStatus', id: status.id, name: status.name, category: next })} />
            <IconButton icon="trash" label={`${t('prj.delete')}: ${status.name}`} onPress={() => void change({ action: 'deleteStatus', id: status.id })} />
          </Row>
        ))}
        <AddName label={t('prj.settings.statusName')} onAdd={(name) => change({ action: 'addStatus', name, category })}>
          <Select label={t('prj.settings.category')} value={category} options={categories} onChange={setCategory} />
        </AddName>
      </Stack>
    </Section>
  )
}

export function Transitions({ config, change }: SettingsProps) {
  const t = useText()
  const rows = [{ id: null, name: t('prj.settings.anyStatus') }, ...config.statuses]
  const targets = (from: number | null) => config.transitions.filter((transition) => transition.fromStatusId === from).map((transition) => String(transition.toStatusId))
  const set = async (from: number | null, wanted: string[]) => {
    const held = targets(from)
    const added = wanted.find((id) => !held.includes(id))
    const removed = config.transitions.find((transition) => transition.fromStatusId === from && !wanted.includes(String(transition.toStatusId)))
    const status = config.statuses.find((entry) => String(entry.id) === added)
    if (status) await change({ action: 'addTransition', name: status.name, fromStatusId: from, toStatusId: status.id })
    if (removed) await change({ action: 'removeTransition', id: removed.id })
  }
  return (
    <Section title={t('prj.settings.transitions')} hint={t('prj.settings.transitionsHint')}>
      <Properties label={t('prj.settings.transitions')}>
        {rows.map((row) => (
          <Property key={row.id ?? 'any'} label={`${row.name} →`}>
            <MultiSelectField
              label={t('prj.workflow.from', { from: row.name })}
              values={targets(row.id)}
              options={config.statuses.filter((status) => status.id !== row.id).map((status) => ({ value: String(status.id), label: status.name, signal: statusSignal(status, config.statuses) }))}
              onChange={(values) => void set(row.id, values)}
            />
          </Property>
        ))}
      </Properties>
    </Section>
  )
}

type Draft = Pick<Column, 'name' | 'wipLimit' | 'statusIds'>

type ColumnsProps = Pick<SettingsProps, 'config' | 'change'> & { partial: boolean }

export function Columns({ config, change, partial }: ColumnsProps) {
  const t = useText()
  const columns: Draft[] = config.columns.map(({ name, wipLimit, statusIds }) => ({ name, wipLimit, statusIds }))
  const save = (next: Draft[]) => void change({ action: 'setColumns', columns: next })
  const replace = (at: number, changes: Partial<Draft>) => save(columns.map((column, index) => (index === at ? { ...column, ...changes } : column)))
  const swap = (at: number) => save(columns.map((column, index) => (index === at - 1 ? columns[at]! : index === at ? columns[at - 1]! : column)))
  const claim = (at: number, ids: number[]) => save(columns.map((column, index) => (index === at ? { ...column, statusIds: ids } : { ...column, statusIds: column.statusIds.filter((id) => !ids.includes(id)) })))
  const drop = (at: number) => {
    const freed = columns[at]?.statusIds ?? []
    const heir = at === 0 ? 1 : at - 1
    if (partial) return save(columns.filter((_, index) => index !== at))
    save(columns.map((column, index) => (index === heir ? { ...column, statusIds: [...column.statusIds, ...freed] } : column)).filter((_, index) => index !== at))
  }
  const limit = (at: number, text: string) => {
    const wanted = text.trim() === '' ? null : Number(text)
    if (wanted === null || (Number.isInteger(wanted) && wanted >= 0)) replace(at, { wipLimit: wanted })
  }
  return (
    <Section title={t('prj.settings.columns')} hint={t('prj.settings.columnsHint')}>
      <Stack gap={3}>
        {config.columns.map((column, index) => (
          <Stack key={column.id} gap={2} columns={3}>
            <TextField label={t('prj.settings.columnName')} maxLength={60} value={column.name} onCommit={(name) => { if (name.trim() !== '' && name !== column.name) replace(index, { name }) }} />
            <TextField label={t('prj.settings.wip')} maxLength={4} value={column.wipLimit === null ? '' : String(column.wipLimit)} onCommit={(text) => limit(index, text)} />
            <MultiSelectField label={t('prj.settings.columnStatuses')} values={column.statusIds.map(String)} options={config.statuses.map((status) => ({ value: String(status.id), label: status.name }))} onChange={(ids) => claim(index, ids.map(Number))} />
            <Row gap={2}>
              <Button variant="text" disabled={index === 0} onPress={() => swap(index)}>{t('prj.settings.moveLeft')}</Button>
              <IconButton icon="trash" label={`${t('prj.delete')}: ${column.name}`} disabled={columns.length === 1} onPress={() => drop(index)} />
            </Row>
          </Stack>
        ))}
        <Row gap={2}>
          <Button variant="outlined" disabled={columns.length >= MOST_COLUMNS} onPress={() => save([...columns, { name: t('prj.settings.newColumn'), wipLimit: null, statusIds: [] }])}>{t('prj.settings.addColumn')}</Button>
        </Row>
      </Stack>
    </Section>
  )
}
