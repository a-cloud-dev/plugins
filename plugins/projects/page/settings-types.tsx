import { Button, List, MultiSelectField, Row, Section, Select, Stack, Text, TextField, useState } from '@a-cloud/ui'
import { ListItem } from './fitting.tsx'
import { PRIORITIES, typeLook, typeMark, useText } from './model.ts'
import { Rich } from './rich.tsx'
import { dropAction } from './settings-lists.tsx'
import { AddName } from './settings-parts.tsx'
import type { SettingsProps } from './settings.tsx'
import { OwnInput, type OwnValue } from './own-field.tsx'
import type { IssueType, OwnField, Layout, Start } from './types.ts'

const NEEDS = ['assignee', 'description', 'labels', 'points', 'dueDate', 'originalEstimate', 'components', 'fixVersions']
const HIDEABLE = ['labels', 'points', 'startDate', 'dueDate', 'originalEstimate', 'components', 'fixVersions', 'affectedVersions']
const NO_START: Start = { priority: null, assignee: null, labels: [] }
const PLAIN: Layout = { needs: [], hidden: [], template: null }
const STARTERS = ['', 'lead', 'me'] as const
const LEVELS = ['0', '1', '2'] as const
const LOOKS = [
  { icon: 'bookmark', color: '#188038' },
  { icon: 'task_alt', color: '#1a73e8' },
  { icon: 'bug_report', color: '#d93025' },
  { icon: 'bolt', color: '#9334e6' },
  { icon: 'checklist', color: '#1a73e8' },
  { icon: 'subdirectory_arrow_right', color: '#1a73e8' },
  { icon: 'flag', color: '#e8710a' },
  { icon: 'rocket_launch', color: '#129eaf' },
] as const

type Choice = { value: string; label: string }

type TypeEditorProps = Pick<SettingsProps, 'change' | 'people'> & { fields: OwnField[]; type: IssueType; projectKey: string; needs: Choice[]; hideable: Choice[]; onClose: () => void }

function TypeEditor({ type, projectKey, needs, hideable, fields, people, change, onClose }: TypeEditorProps) {
  const t = useText()
  const layout = type.layout ?? PLAIN
  const set = (changes: Partial<Layout>, name = type.name) => void change({ action: 'editType', id: type.id, name, layout: { ...layout, ...changes } })
  const start = layout.start ?? NO_START
  const begin = (changes: Partial<Start>) => set({ start: { ...start, ...changes } })
  const own = (id: number, value: OwnValue) => {
    const { [String(id)]: _, ...others } = start.values ?? {}
    begin({ values: value === null ? others : { ...others, [id]: value } })
  }
  return (
    <Stack gap={3}>
      <TextField label={`${t('prj.field.type')}: ${type.name}`} maxLength={60} value={type.name} onCommit={(name) => { if (name.trim() !== '' && name !== type.name) set({}, name) }} />
      <MultiSelectField label={t('prj.layout.needs')} values={layout.needs} options={needs.filter((need) => !layout.hidden.includes(need.value))} onChange={(values) => set({ needs: values })} />
      <MultiSelectField label={t('prj.layout.hidden')} values={layout.hidden} options={hideable.filter((field) => !layout.needs.includes(field.value))} onChange={(hidden) => set({ hidden })} />
      <Select label={t('prj.layout.priority')} value={String(start.priority ?? '')} options={[{ value: '', label: t('prj.layout.usual') }, ...PRIORITIES.map((entry) => ({ value: String(entry.value), label: t(entry.key) }))]} onChange={(value) => begin({ priority: value === '' ? null : Number(value) })} />
      <Select label={t('prj.layout.starter')} value={start.assignee ?? ''} options={STARTERS.map((id) => ({ value: id, label: t(id === '' ? 'prj.unassigned' : `prj.layout.starter.${id}`) }))} onChange={(assignee) => begin({ assignee: assignee || null })} />
      <TextField label={t('prj.layout.startLabels')} maxLength={400} value={start.labels.join(' ')} onCommit={(text) => begin({ labels: text.split(/\s+/).filter(Boolean) })} />
      {fields.map((field) => <OwnInput key={field.id} field={{ ...field, name: t('prj.layout.startOwn', { name: field.name }) }} people={people} value={start.values?.[field.id]} onChange={(value) => own(field.id, value)} />)}
      <Text tone="muted">{t('prj.layout.template')}</Text>
      <Rich label={t('prj.layout.template')} placeholder={t('prj.layout.templateHint')} value={layout.template} projectKey={projectKey} onSave={(template) => set({ template })} />
      <Row><Button variant="outlined" onPress={onClose}>{t('prj.close')}</Button></Row>
    </Stack>
  )
}

export function Types({ project, config, people, change }: SettingsProps) {
  const t = useText()
  const [level, setLevel] = useState('1')
  const [opened, setOpened] = useState<number | null>(null)
  const edited = config.types.find((type) => type.id === opened)
  const [look, setLook] = useState<string>('task_alt')
  const chosen = LOOKS.find((entry) => entry.icon === look) ?? LOOKS[1]
  const looks = LOOKS.map((entry) => ({ value: entry.icon, label: t(`prj.look.${entry.icon}`), mark: { kind: 'icon', label: t(`prj.look.${entry.icon}`), ...typeLook({ id: 0, name: '', level: 1, ...entry }) } as const }))
  const own = config.fields.map((field) => ({ value: `field:${field.id}`, label: field.name }))
  const listed = (ids: string[]) => [...ids.map((id) => ({ value: id, label: t(`prj.layout.${id}`) })), ...own]
  const needs = listed(NEEDS)
  const hideable = listed(HIDEABLE)
  const names = (ids: string[]) => ids.map((id) => needs.find((need) => need.value === id)?.label ?? '').filter(Boolean).join(', ')
  return (
    <Section title={t('prj.settings.types')}>
      <Stack gap={3}>
        <List label={t('prj.settings.types')}>
          {config.types.map((type) => (
            <ListItem key={type.id} title={type.name} meta={t(`prj.level.${type.level}`)} description={type.layout?.needs.length ? t('prj.step.needs', { list: names(type.layout.needs) }) : undefined} selected={type.id === opened} leading={[typeMark(type)]} actions={dropAction(`${t('prj.delete')}: ${type.name}`)} onPress={() => setOpened(type.id === opened ? null : type.id)} onAction={() => void change({ action: 'deleteType', id: type.id })} />
          ))}
        </List>
        {edited ? (
          <TypeEditor key={edited.id} type={edited} projectKey={project.key} needs={needs} hideable={hideable} fields={config.fields} people={people} change={change} onClose={() => setOpened(null)} />
        ) : (
          <AddName place={`type:${project.id}`} label={t('prj.settings.typeName')} onAdd={(name) => change({ action: 'addType', name, icon: chosen.icon, color: chosen.color, level: Number(level) })}>
            <Select label={t('prj.settings.look')} value={chosen.icon} options={looks} onChange={setLook} />
            <Select label={t('prj.settings.level')} value={level} options={LEVELS.map((id) => ({ value: id, label: t(`prj.level.${id}`) }))} onChange={setLevel} />
          </AddName>
        )}
      </Stack>
    </Section>
  )
}
