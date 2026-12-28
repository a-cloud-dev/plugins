import { Button, IconButton, List, MultiSelectField, Properties, Property, Row, Section, Select, Stack, Text, TextField, ToggleChip, useNarrow, useRemember, useState } from '@a-cloud/ui'
import { ListItem } from './fitting.tsx'
import { Several } from './several.tsx'
import { DropStatus } from './drop-status.tsx'
import { statusSignal, typeMark, useText } from './model.ts'
import { CATEGORIES, Diagram } from './settings-diagram.tsx'
import { AddName } from './settings-parts.tsx'
import { Steps } from './settings-steps.tsx'
import type { SettingsProps } from './settings.tsx'
import type { Column } from './types.ts'

const MOST_COLUMNS = 20

type Opened = { opened: number | null; onOpen: (id: number | null) => void }

function Statuses({ project, config, change, opened, onOpen }: Pick<SettingsProps, 'project' | 'config' | 'change'> & Opened) {
  const t = useText()
  const [category, setCategory] = useState('todo')
  const [leaving, setLeaving] = useState<number | null>(null)
  const left = config.statuses.find((status) => status.id === leaving)
  const chosen = config.statuses.find((status) => status.id === opened)
  const rename = (name: string, next: string) => void change({ action: 'renameStatus', id: opened, name, category: next })
  const categories = CATEGORIES.map((id) => ({ value: id, label: t(`prj.cat.${id}`) }))
  return (
    <Section title={t('prj.settings.statuses')} hint={t('prj.settings.statusesHint')}>
      <Stack gap={2}>
        <List label={t('prj.settings.statuses')}>
          {config.statuses.map((status) => (
            <ListItem
              key={status.id}
              title={status.name}
              meta={t(`prj.cat.${status.category}`)}
              leading={[{ kind: 'icon', icon: 'check', label: t('prj.field.status'), signal: statusSignal(status, config.statuses) }]}
              selected={status.id === opened}
              actions={[{ id: 'delete', icon: 'trash', label: `${t('prj.delete')}: ${status.name}` }]}
              onPress={() => onOpen(status.id === opened ? null : status.id)}
              onAction={() => setLeaving(status.id)}
            />
          ))}
        </List>
        {left ? <DropStatus key={left.id} status={left} statuses={config.statuses} onDrop={(heir) => { setLeaving(null); void change({ action: 'deleteStatus', id: left.id, heir }) }} onClose={() => setLeaving(null)} /> : null}
        {chosen ? (
          <Stack gap={2}>
            <TextField label={`${t('prj.field.status')}: ${chosen.name}`} autoFocus maxLength={60} value={chosen.name} onCommit={(name) => { if (name.trim() !== '' && name !== chosen.name) rename(name, chosen.category) }} />
            <Select label={`${t('prj.settings.category')}: ${chosen.name}`} value={chosen.category} options={categories} onChange={(next) => rename(chosen.name, next)} />
            <Row><Button variant="outlined" onPress={() => onOpen(null)}>{t('prj.close')}</Button></Row>
          </Stack>
        ) : (
          <AddName place={`status:${project.id}`} label={t('prj.settings.statusName')} onAdd={(name) => change({ action: 'addStatus', name, category })}>
            <Select label={t('prj.settings.category')} value={category} options={categories} onChange={setCategory} />
          </AddName>
        )}
      </Stack>
    </Section>
  )
}

type TransitionsProps = Pick<SettingsProps, 'config' | 'change' | 'drawing'> & { typeId: number | null; onOpen: (id: number) => void }

function Transitions({ config, change, drawing, typeId, onOpen }: TransitionsProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const [drawn, setDrawn] = useRemember(!isNarrow, 'workflow.drawn')
  const ways = config.transitions.filter((transition) => transition.typeId === typeId)
  const rows = [{ id: null, name: t('prj.settings.anyStatus') }, ...config.statuses]
  const targets = (from: number | null) => ways.filter((transition) => transition.fromStatusId === from).map((transition) => String(transition.toStatusId))
  const set = async (from: number | null, wanted: string[]) => {
    const held = targets(from)
    const added = wanted.find((id) => !held.includes(id))
    const removed = ways.find((transition) => transition.fromStatusId === from && !wanted.includes(String(transition.toStatusId)))
    const status = config.statuses.find((entry) => String(entry.id) === added)
    if (status) await change({ action: 'addTransition', name: status.name, typeId, fromStatusId: from, toStatusId: status.id })
    if (removed) await change({ action: 'removeTransition', id: removed.id })
  }
  return (
    <Section title={t('prj.settings.transitions')} hint={t('prj.settings.transitionsHint')}>
      <Stack gap={3}>
        <Row gap={2} wrap>
          <ToggleChip label={t('prj.workflow.asDrawing')} pressed={drawn} onChange={setDrawn} />
        </Row>
        {drawn ? <Diagram config={config} change={change} drawing={drawing} typeId={typeId} ways={ways} onOpen={onOpen} /> : (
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
        )}
      </Stack>
    </Section>
  )
}

export function Workflow(props: SettingsProps) {
  const t = useText()
  const { config, change, drawing } = props
  const [opened, setOpened] = useState<number | null>(null)
  const [chosen, setChosen] = useState('')
  const type = config.types.find((entry) => String(entry.id) === chosen)
  const isOwn = (id: number) => config.transitions.some((transition) => transition.typeId === id)
  const types = [{ value: '', label: t('prj.workflow.shared') }, ...config.types.map((entry) => ({ value: String(entry.id), label: isOwn(entry.id) ? t('prj.workflow.own', { type: entry.name }) : entry.name, mark: typeMark(entry) }))]
  const separate = (own: boolean) => void change({ action: 'ownWorkflow', typeId: type?.id, own })
  const typeId = type?.id ?? null
  return (
    <Stack gap={6}>
      <Stack gap={3}>
        <Row gap={2} wrap>
          <Select label={t('prj.workflow.of')} value={chosen} options={types} onChange={setChosen} />
        </Row>
        {type && !isOwn(type.id) ? (
          <Row gap={2} wrap>
            <Text tone="muted">{t('prj.workflow.uses', { type: type.name })}</Text>
            <Button variant="outlined" onPress={() => separate(true)}>{t('prj.workflow.separate')}</Button>
          </Row>
        ) : (
          <Stack key={chosen} gap={6}>
            <Transitions config={config} change={change} drawing={drawing} typeId={typeId} onOpen={setOpened} />
            <Statuses key={opened ?? 'none'} project={props.project} config={config} change={change} opened={opened} onOpen={setOpened} />
            <Steps project={props.project} config={config} people={props.people} change={change} typeId={typeId} />
            {type ? <Row gap={2}><Button variant="outlined" onPress={() => separate(false)}>{t('prj.workflow.join')}</Button></Row> : null}
          </Stack>
        )}
      </Stack>
    </Stack>
  )
}

type Draft = Pick<Column, 'name' | 'wipLimit' | 'statusIds'>

type ColumnsProps = Pick<SettingsProps, 'config' | 'change'> & { partial: boolean }

export function Columns({ config, change, partial }: ColumnsProps) {
  const t = useText()
  const columns: Draft[] = config.columns.map(({ name, wipLimit, statusIds }) => ({ name, wipLimit, statusIds }))
  const save = (next: Draft[]) => change({ action: 'setColumns', columns: next })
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
            <Several label={t('prj.settings.columnStatuses')} values={column.statusIds.map(String)} options={config.statuses.map((status) => ({ value: String(status.id), label: status.name }))} onChange={(ids) => claim(index, ids.map(Number))} />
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
