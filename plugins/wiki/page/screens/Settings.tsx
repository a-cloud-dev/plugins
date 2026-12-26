import { AppHeader, Avatar, Button, Form, IconButton, List, ListItem, Row, Section, Select, Spacer, Stack, Tag, TextField, useForm, useState, useT, useVisit } from '@a-cloud/ui'
import { PeoplePicker } from '../dialogs/PeoplePicker.tsx'
import { put } from '../generated.ts'
import { useAct, type Act } from '../shared/act.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { fill } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { ShortcutSettings } from '../shared/Shortcuts.tsx'
import { ACCESS, readRole, ROLES } from '../shared/roles.ts'
import { EVERYONE, type FrameData, type Grant, type Party, type Space, type TemplateRow } from '../shared/types.ts'
import { inWords } from '../shared/visits.ts'

export type SettingsData = { frame: FrameData; grants: Grant[]; templates: TemplateRow[] }

function Details({ space, act }: { space: Space; act: Act }) {
  const t = useT()
  const form = useForm({ name: space.name, description: space.description, emoji: space.emoji, colour: space.colour })
  return (
    <Section title={t('settings.details')}>
      <Form error={form.error ?? inWords(form.errors, t).visit} onSubmit={() => form.put(put(`/spaces/${space.key}`), { onSuccess: () => act.say(t('saved')) })}>
        <Stack gap={3}>
          <TextField label={t('space.name')} required maxLength={120} {...form.field('name')} />
          <TextField label={t('emoji.pick')} hint={t('emoji.hint')} maxLength={16} {...form.field('emoji')} />
          <TextField label={t('space.description')} multiline maxLength={2000} {...form.field('description')} />
          <Row>
            <Button type="submit" variant="filled" disabled={form.processing}>
              {t('save')}
            </Button>
          </Row>
        </Stack>
      </Form>
    </Section>
  )
}

function Access({ space, grants, act }: { space: Space; grants: Grant[]; act: Act }) {
  const t = useT()
  const everyone = grants.find((grant) => grant.kind === 'everyone')
  const people = grants.filter((grant) => grant !== everyone)
  const set = (party: Party, role: string | null) => void act.run('put', `/spaces/${space.key}/grants`, { party: { kind: party.kind, id: party.id }, role })
  return (
    <Section title={t('settings.access')} hint={t('settings.access.hint')}>
      <Stack gap={2}>
        {space.personal ? null : (
          <Row gap={2}>
            <Avatar name={t('people.everyone')} showName />
            <Spacer />
            <Select
              label={fill(t('settings.roleFor'), { name: t('people.everyone') })}
              compact
              value={everyone?.role ?? ''}
              onChange={(value) => set(EVERYONE, readRole(value))}
              options={ACCESS.map((value) => ({ value, label: value === '' ? t('access.closed') : t(`role.${value}`) }))}
            />
          </Row>
        )}
        {people.map((grant) => (
          <Row key={`${grant.kind}:${grant.id}`} gap={2}>
            <Avatar name={grant.name} showName />
            {grant.kind === 'group' ? <Tag label={t('people.group')} icon="people" /> : null}
            <Spacer />
            <Select label={fill(t('settings.roleFor'), { name: grant.name })} compact value={grant.role} onChange={(role) => set(grant, role)} options={ROLES.map((value) => ({ value, label: t(`role.${value}`) }))} />
            <IconButton icon="close" label={fill(t('people.remove'), { name: grant.name })} onPress={() => set(grant, null)} />
          </Row>
        ))}
        <PeoplePicker label={t('people.add')} without={grants} onPick={(party) => set(party, 'edit')} />
      </Stack>
    </Section>
  )
}

function Templates({ space, templates, act }: { space: Space; templates: TemplateRow[]; act: Act }) {
  const t = useT()
  const visit = useVisit()
  const [doomed, setDoomed] = useState<TemplateRow | null>(null)
  const path = (row: TemplateRow) => `/spaces/${space.key}/templates/${row.custom}`
  const admin = space.role === 'admin'
  const share = (row: TemplateRow) => void act.run('put', `${path(row)}/shared`, { on: !row.shared }, t(row.shared ? 'settings.templates.unshared' : 'settings.templates.shared'))
  const remove = (row: TemplateRow) => void act.run('delete', path(row)).then(() => setDoomed(null))
  return (
    <Section title={t('settings.templates')} hint={t('settings.templates.hint')} actions={[{ id: 'new', label: t('template.new') }]} onAction={() => void visit('get', `/spaces/${space.key}/template`)}>
      <List empty={t('settings.templates.empty')}>
        {templates.map((row) => (
          <ListItem
            key={row.id}
            title={row.title}
            description={row.description}
            leading={[{ kind: 'text', text: row.emoji || '📄' }]}
            meta={row.shared ? t('template.group.all') : undefined}
            to={admin || !row.shared ? `${path(row)}/edit` : undefined}
            actions={[
              ...(admin ? [{ id: 'share', icon: 'share' as const, label: t(row.shared ? 'settings.templates.unshare' : 'settings.templates.share') }] : []),
              ...(admin || !row.shared
                ? [
                    { id: 'edit', icon: 'edit' as const, label: t('settings.templates.edit') },
                    { id: 'delete', icon: 'trash' as const, label: t('settings.templates.delete'), danger: true },
                  ]
                : []),
            ]}
            onAction={(action) => {
              if (action === 'share') share(row)
              else if (action === 'edit') void visit('get', `${path(row)}/edit`)
              else setDoomed(row)
            }}
            below={doomed?.id === row.id ? <Confirm question={fill(t('settings.templates.sure'), { title: doomed.title })} action={t('settings.templates.delete')} busy={act.busy} onConfirm={() => remove(doomed)} onCancel={() => setDoomed(null)} /> : undefined}
          />
        ))}
      </List>
    </Section>
  )
}

function Archive({ space, act }: { space: Space; act: Act }) {
  const t = useT()
  const [key, setKey] = useState('')
  const set = (on: boolean) => void act.run('put', `/spaces/${space.key}/archived`, { on }, t(on ? 'settings.archived' : 'settings.restored'))
  if (!space.archived) {
    return (
      <Section title={t('settings.danger')} hint={t('settings.archive.hint')}>
        <Row>
          <Button onPress={() => set(true)}>{t('settings.archive')}</Button>
        </Row>
      </Section>
    )
  }
  return (
    <Section title={t('settings.danger')} hint={fill(t('settings.delete.hint'), { key: space.key })}>
      <Row>
        <Button onPress={() => set(false)}>{t('settings.unarchive')}</Button>
      </Row>
      <TextField label={t('space.key')} value={key} onChange={setKey} />
      <Row>
        <Button variant="danger" disabled={key !== space.key || act.busy} onPress={() => void act.run('delete', `/spaces/${space.key}`, { key })}>
          {t('settings.delete')}
        </Button>
      </Row>
    </Section>
  )
}

export function Settings({ frame, grants, templates }: SettingsData) {
  const t = useT()
  const act = useAct()
  const { space } = frame
  if (!space) return null
  return (
    <Frame title={t('space.settings')} frame={frame} at="settings" act={act}>
      <AppHeader title={t('space.settings')} />
      <Stack gap={6}>
        <Details space={space} act={act} />
        <Access space={space} grants={grants} act={act} />
        <ShortcutSettings space={space} shortcuts={frame.shortcuts} act={act} />
        <Templates space={space} templates={templates} act={act} />
        <Archive space={space} act={act} />
      </Stack>
    </Frame>
  )
}
