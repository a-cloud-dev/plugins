import { List, ListItem, Section, Select, Stack, TextField, useState } from '@a-cloud/ui'
import { typeLook, typeMark, useText } from './model.ts'
import { AddName } from './settings-parts.tsx'
import type { SettingsProps } from './settings.tsx'

const LEVELS = ['0', '1', '2'] as const
const KINDS = ['text', 'number', 'date', 'select', 'multiselect', 'user'] as const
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

const dropAction = (label: string) => [{ id: 'drop', icon: 'trash', label, danger: true } as const]

export function Types({ config, change }: SettingsProps) {
  const t = useText()
  const [level, setLevel] = useState('1')
  const [look, setLook] = useState<string>('task_alt')
  const chosen = LOOKS.find((entry) => entry.icon === look) ?? LOOKS[1]
  const looks = LOOKS.map((entry) => ({ value: entry.icon, label: t(`prj.look.${entry.icon}`), mark: { kind: 'icon', label: t(`prj.look.${entry.icon}`), ...typeLook({ id: 0, name: '', level: 1, ...entry }) } as const }))
  return (
    <Section title={t('prj.settings.types')} hint={t('prj.settings.typesHint')}>
      <Stack gap={3}>
        <List label={t('prj.settings.types')}>
          {config.types.map((type) => (
            <ListItem key={type.id} title={type.name} meta={t(`prj.level.${type.level}`)} leading={[typeMark(type)]} actions={dropAction(`${t('prj.delete')}: ${type.name}`)} onAction={() => void change({ action: 'deleteType', id: type.id })} />
          ))}
        </List>
        <AddName label={t('prj.settings.typeName')} onAdd={(name) => change({ action: 'addType', name, icon: chosen.icon, color: chosen.color, level: Number(level) })}>
          <Select label={t('prj.settings.look')} value={chosen.icon} options={looks} onChange={setLook} />
          <Select label={t('prj.settings.level')} value={level} options={LEVELS.map((id) => ({ value: id, label: t(`prj.level.${id}`) }))} onChange={setLevel} />
        </AddName>
      </Stack>
    </Section>
  )
}

export function Fields({ config, change }: SettingsProps) {
  const t = useText()
  const [kind, setKind] = useState('text')
  const [options, setOptions] = useState('')
  const hasOptions = kind === 'select' || kind === 'multiselect'
  const listed = options.split(',').map((option) => option.trim()).filter(Boolean)
  const add = async (name: string) => {
    const isAdded = await change({ action: 'addField', name, kind, options: hasOptions ? listed : [] })
    if (isAdded) setOptions('')
    return isAdded
  }
  return (
    <Section title={t('prj.settings.fields')} hint={t('prj.settings.fieldsHint')}>
      <Stack gap={3}>
        <List label={t('prj.settings.fields')} empty={t('prj.settings.fieldsNone')}>
          {config.fields.map((field) => (
            <ListItem key={field.id} title={field.name} description={field.options.length > 0 ? field.options.join(', ').slice(0, 400) : undefined} meta={t(`prj.fieldKind.${field.kind}`)} actions={dropAction(`${t('prj.delete')}: ${field.name}`)} onAction={() => void change({ action: 'deleteField', id: field.id })} />
          ))}
        </List>
        <AddName label={t('prj.settings.fieldName')} onAdd={add}>
          <Select label={t('prj.settings.fieldKind')} value={kind} options={KINDS.map((id) => ({ value: id, label: t(`prj.fieldKind.${id}`) }))} onChange={setKind} />
          {hasOptions ? <TextField label={t('prj.settings.fieldOptions')} hint={t('prj.settings.fieldOptionsHint')} value={options} onChange={setOptions} /> : null}
        </AddName>
      </Stack>
    </Section>
  )
}

export function Components({ config, change }: SettingsProps) {
  const t = useText()
  return (
    <Section title={t('prj.settings.components')} hint={t('prj.settings.componentsHint')}>
      <Stack gap={3}>
        <List label={t('prj.settings.components')} empty={t('prj.settings.componentsNone')}>
          {config.components.map((component) => (
            <ListItem key={component.id} title={component.name} actions={dropAction(`${t('prj.delete')}: ${component.name}`)} onAction={() => void change({ action: 'deleteComponent', id: component.id })} />
          ))}
        </List>
        <AddName label={t('prj.settings.componentName')} onAdd={(name) => change({ action: 'addComponent', name })} />
      </Stack>
    </Section>
  )
}
