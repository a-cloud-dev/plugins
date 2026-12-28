import { Checkbox, Dialog, Form, List, Section, Select, Stack, TextField, useState } from '@a-cloud/ui'
import { listAddress } from './address.ts'
import { Buttons } from './ask.tsx'
import { ListItem } from './fitting.tsx'
import { useText } from './model.ts'
import { AddName } from './settings-parts.tsx'
import type { SettingsProps } from './settings.tsx'
import { useSure } from './sure.tsx'
import type { Component, Person } from './types.ts'

type EditProps = { component: Component; people: Person[]; onSave: (change: object) => Promise<boolean>; onClose: () => void }

function Edit({ component, people, onSave, onClose }: EditProps) {
  const t = useText()
  const [draft, setDraft] = useState({ name: component.name, description: component.description ?? '', leadId: component.leadId ?? '', assigns: component.assigns === true })
  const set = (changes: Partial<typeof draft>) => setDraft({ ...draft, ...changes })
  const submit = async () => {
    if (await onSave({ action: 'editComponent', id: component.id, ...draft, leadId: draft.leadId || null })) onClose()
  }
  const leads = [{ value: '', label: t('prj.component.noLead') }, ...people.map((person) => ({ value: person.id, label: person.name, mark: { kind: 'avatar', name: person.name } as const }))]
  return (
    <Dialog title={component.name} open onClose={onClose}>
      <Form onSubmit={() => void submit()}>
        <TextField label={t('prj.component.name')} required maxLength={60} value={draft.name} onChange={(name) => set({ name })} />
        <TextField label={t('prj.project.description')} maxLength={500} value={draft.description} onChange={(description) => set({ description })} />
        <Select label={t('prj.component.lead')} search value={draft.leadId} options={leads} onChange={(leadId) => set({ leadId })} />
        {draft.leadId === '' ? null : <Checkbox label={t('prj.component.assigns')} checked={draft.assigns} onChange={(assigns) => set({ assigns })} />}
        <Buttons label={t('prj.save')} disabled={draft.name.trim() === ''} onClose={onClose} />
      </Form>
    </Dialog>
  )
}

export function Components({ project, config, people, change }: SettingsProps) {
  const t = useText()
  const [editing, setEditing] = useState<Component | null>(null)
  const { ask, question } = useSure()
  const nameOf = (id: string) => people.find((person) => person.id === id)?.name ?? t('prj.deletedUser')
  const actions = (name: string) => [
    { id: 'edit', icon: 'edit', label: `${t('prj.edit')}: ${name}` } as const,
    { id: 'drop', icon: 'trash', label: `${t('prj.delete')}: ${name}`, danger: true } as const,
  ]
  return (
    <Section title={t('prj.settings.components')}>
      <Stack gap={3}>
        <List label={t('prj.settings.components')} empty={t('prj.settings.componentsNone')}>
          {config.components.map((component) => (
            <ListItem
              key={component.id}
              title={component.name}
              to={listAddress(`/${project.key}/issues`, { q: `component = "${component.name.replaceAll('"', '')}"` })}
              description={component.description || undefined}
              meta={component.assigns ? t('prj.component.gets') : undefined}
              trailing={component.leadId ? [{ kind: 'avatar', name: nameOf(component.leadId) }] : undefined}
              actions={actions(component.name)}
              onAction={(action) => (action === 'edit' ? setEditing(component) : ask({ title: `${t('prj.delete')}: ${component.name}`, body: t('prj.sure.component'), run: () => void change({ action: 'deleteComponent', id: component.id }) }))}
            />
          ))}
        </List>
        <AddName place={`component:${project.id}`} label={t('prj.settings.componentName')} onAdd={(name) => change({ action: 'addComponent', name })} />
      </Stack>
      {question}
      {editing ? <Edit key={editing.id} component={editing} people={people} onSave={change} onClose={() => setEditing(null)} /> : null}
    </Section>
  )
}
