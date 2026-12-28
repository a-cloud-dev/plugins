import { List, Section, Select, Stack, TextField, useState } from '@a-cloud/ui'
import { ListItem } from './fitting.tsx'
import { useText } from './model.ts'
import { FieldEditor, isChoice } from './field-editor.tsx'
import { spelled, summed } from './pairs.ts'
import { AddName } from './settings-parts.tsx'
import { useDraft } from './unsaved.ts'
import type { SettingsProps } from './settings.tsx'
import { useSure } from './sure.tsx'

const KINDS = ['text', 'paragraph', 'number', 'date', 'moment', 'select', 'multiselect', 'cascade', 'user', 'people', 'url'] as const

export const dropAction = (label: string) => [{ id: 'drop', icon: 'trash', label, danger: true } as const]

export function Fields({ project, config, change }: SettingsProps) {
  const t = useText()
  const { ask, question } = useSure()
  const { draft: { kind, options }, set, forget } = useDraft(`field.kind:${project.id}`, { kind: 'text', options: '' })
  const setOptions = (next: string) => set({ options: next })
  const [opened, setOpened] = useState<number | null>(null)
  const chosen = config.fields.find((field) => field.id === opened)
  const hasOptions = isChoice(kind)
  const listed = options.split(',').map((option) => (kind === 'cascade' ? spelled(option) : option.trim())).filter(Boolean)
  const turn = (next: string) => {
    set({ kind: next, ...((next === 'number') !== (kind === 'number') ? { options: '' } : {}) })
  }
  const add = async (name: string) => {
    const isAdded = await change({ action: 'addField', name, kind, options: kind === 'number' ? [options] : hasOptions ? listed : [] })
    if (isAdded) forget()
    return isAdded
  }
  return (
    <Section title={t('prj.settings.fields')}>
      <Stack gap={3}>
        <List label={t('prj.settings.fields')} empty={t('prj.settings.fieldsNone')}>
          {config.fields.map((field) => (
            <ListItem key={field.id} title={field.name} description={field.options.length > 0 ? (field.kind === 'cascade' ? summed(field.options) : field.options.join(', ')).slice(0, 400) : undefined} meta={t(`prj.fieldKind.${field.kind}`)} selected={field.id === opened} onPress={() => setOpened(field.id === opened ? null : field.id)} actions={dropAction(`${t('prj.delete')}: ${field.name}`)} onAction={() => ask({ title: `${t('prj.delete')}: ${field.name}`, body: t('prj.sure.field'), run: () => void change({ action: 'deleteField', id: field.id }) })} />
          ))}
        </List>
        {question}
        {chosen ? <FieldEditor key={chosen.id} field={chosen} change={change} onClose={() => setOpened(null)} /> : null}
        <AddName place={`field:${project.id}`} label={t('prj.settings.fieldName')} onAdd={add}>
          <Select label={t('prj.settings.fieldKind')} value={kind} options={KINDS.map((id) => ({ value: id, label: t(`prj.fieldKind.${id}`) }))} onChange={turn} />
          {kind === 'number' ? <TextField label={t('prj.settings.fieldUnit')} hint={t('prj.settings.fieldUnitHint')} maxLength={12} value={options} onChange={setOptions} /> : hasOptions ? <TextField label={t('prj.settings.fieldOptions')} hint={t(kind === 'cascade' ? 'prj.settings.fieldPairsHint' : 'prj.settings.fieldOptionsHint')} value={options} onChange={setOptions} /> : null}
        </AddName>
      </Stack>
    </Section>
  )
}
