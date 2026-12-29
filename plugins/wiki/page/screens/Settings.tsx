import { Access, AppHeader, Button, Dialog, Form, List, ListColumn, ListItem, Row, Select, Stack, Text, TextField, useForm, useFormat, useNarrow, useState, useT, useVisit } from '@a-cloud/ui'
import { partyOf, useParties, whoOf } from '../dialogs/parties.ts'
import { put } from '../generated.ts'
import { useAct, type Act } from '../shared/act.ts'
import { Frame } from '../shared/Frame.tsx'
import { ShortcutSettings } from '../shared/Shortcuts.tsx'
import { ACCESS, readRole, ROLES } from '../shared/roles.ts'
import { EVERYONE, type FrameData, type Grant, type Party, type Space, type TemplateRow } from '../shared/types.ts'
import { inWords } from '../shared/visits.ts'

const MOST_SHOWN = 200
const PARTS = ['details', 'access', 'shortcuts', 'templates', 'archive'] as const

export type SettingsData = { frame: FrameData; grants: Grant[]; templates: TemplateRow[]; part: string }

type DetailsForm = ReturnType<typeof useForm<{ name: string; description: string; emoji: string; colour: string }>>

function Details({ space, form, isChanged, act }: { space: Space; form: DetailsForm; isChanged: boolean; act: Act }) {
  const t = useT()
  return (
    <Form error={form.error ?? inWords(form.errors, t).visit} onSubmit={() => form.put(put(`/spaces/${space.key}`), { onSuccess: () => act.say(t('saved')) })}>
      <Stack gap={3}>
        <TextField label={t('space.name')} required maxLength={120} {...form.field('name')} />
        <TextField label={t('emoji.pick')} hint={t('emoji.hint')} maxLength={16} {...form.field('emoji')} />
        <TextField label={t('space.description')} multiline maxLength={2000} {...form.field('description')} />
        <Row>
          <Button type="submit" variant="filled" disabled={form.processing || !isChanged}>
            {t('save')}
          </Button>
        </Row>
      </Stack>
    </Form>
  )
}

function Rights({ space, grants, act }: { space: Space; grants: Grant[]; act: Act }) {
  const t = useT()
  const search = useParties((who) => who)
  const everyone = grants.find((grant) => grant.kind === 'everyone')
  const people = grants.filter((grant) => grant !== everyone)
  const set = (party: Party, role: string | null) => void act.run('put', `/spaces/${space.key}/grants`, { party: { kind: party.kind, id: party.id }, role })
  const give = ({ id, role }: { id: string; role?: string | undefined }) => set(partyOf({ id }), role ?? 'edit')
  return (
      <Stack gap={3}>
        <Text tone="muted">{t('settings.access.hint')}</Text>
        {space.personal ? null : (
          <Select
            label={t('people.everyone')}
            value={everyone?.role ?? ''}
            onChange={(value) => set(EVERYONE, readRole(value))}
            options={ACCESS.map((value) => ({ value, label: value === '' ? t('access.closed') : t(`role.${value}`) }))}
          />
        )}
        {search.failed ? <Text tone="danger">{t('load.failed')}</Text> : null}
        <Access
          label={t('people.results')}
          roles={ROLES.map((value) => ({ value, label: t(`role.${value}`) }))}
          entries={people.slice(0, MOST_SHOWN).map((grant) => ({ ...whoOf(grant), role: grant.role }))}
          total={people.length}
          disabled={act.busy}
          {...(search.found ? { found: search.found } : {})}
          onSearch={search.onSearch}
          onAdd={give}
          onRole={give}
          onRemove={(id) => set(partyOf({ id }), null)}
        />
      </Stack>
  )
}

function Templates({ space, templates, act }: { space: Space; templates: TemplateRow[]; act: Act }) {
  const t = useT()
  const { fill } = useFormat()
  const visit = useVisit()
  const [doomed, setDoomed] = useState<TemplateRow | null>(null)
  const path = (row: TemplateRow) => `/spaces/${space.key}/templates/${row.custom}`
  const admin = space.role === 'admin'
  const share = (row: TemplateRow) => void act.run('put', `${path(row)}/shared`, { on: !row.shared }, t(row.shared ? 'settings.templates.unshared' : 'settings.templates.shared'))
  const remove = (row: TemplateRow) => void act.run('delete', path(row)).then(() => setDoomed(null))
  return (
    <Stack gap={3}>
      <Text tone="muted">{t('settings.templates.hint')}</Text>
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
          />
        ))}
      </List>
      <Row>
        <Button to={`/spaces/${space.key}/template`}>{t('template.new')}</Button>
      </Row>
      <Dialog
        title={fill('settings.templates.sure', { title: doomed?.title ?? '' })}
        open={doomed !== null}
        confirm={{ label: t('settings.templates.delete'), danger: true, disabled: act.busy }}
        onConfirm={() => (doomed ? remove(doomed) : undefined)}
        onClose={() => setDoomed(null)}
      />
    </Stack>
  )
}

function Archive({ space, act }: { space: Space; act: Act }) {
  const t = useT()
  const { fill } = useFormat()
  const [key, setKey] = useState<string | null>(null)
  const set = (on: boolean) => act.run('put', `/spaces/${space.key}/archived`, { on }, t(on ? 'settings.archived' : 'settings.restored'))
  const archive = async () => {
    if (await set(true)) act.offer(t('settings.archived'), () => set(false))
  }
  return (
    <Stack gap={3}>
      <Text tone="muted">{t(space.archived ? 'settings.delete.about' : 'settings.archive.hint')}</Text>
      <Row gap={2}>
        {space.archived ? <Button disabled={act.busy} onPress={() => void set(false)}>{t('settings.unarchive')}</Button> : <Button disabled={act.busy} onPress={() => void archive()}>{t('settings.archive')}</Button>}
        {space.archived ? <Button variant="danger" onPress={() => setKey('')}>{t('settings.delete')}</Button> : null}
      </Row>
      <Dialog
        title={t('settings.delete')}
        description={fill('settings.delete.hint', { key: space.key })}
        open={key !== null}
        confirm={{ label: t('settings.delete'), danger: true, disabled: key !== space.key || act.busy }}
        onConfirm={() => void act.run('delete', `/spaces/${space.key}`, { key })}
        onClose={() => setKey(null)}
      >
        <TextField label={t('space.key')} value={key ?? ''} onChange={setKey} />
      </Dialog>
    </Stack>
  )
}

export function Settings({ frame, grants, templates, part }: SettingsData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const isNarrow = useNarrow()
  const { space } = frame
  const kept = { name: space?.name ?? '', description: space?.description ?? '', emoji: space?.emoji ?? '', colour: space?.colour ?? '' }
  const form = useForm(kept)
  const isChanged = form.data.name !== kept.name || form.data.description !== kept.description || form.data.emoji !== kept.emoji
  if (!space) return null
  const shown = PARTS.find((one) => one === part) ?? 'details'
  const go = (next: string) => void visit('get', `/spaces/${space.key}/settings${next === '' ? '' : `?part=${next}`}`, undefined, { only: ['part'] })
  return (
    <Frame title={t('space.settings')} frame={frame} at="settings" act={act} unsaved={isChanged}>
      <ListColumn label={t('space.settings')} open={part !== ''} onBack={() => go('')}>
        <List label={t('space.settings')}>
          {PARTS.map((one) => (
            <ListItem key={one} id={one} title={t(`settings.part.${one}`)} selected={one === shown && !(isNarrow && part === '')} onPress={() => go(one)} />
          ))}
        </List>
      </ListColumn>
      <AppHeader title={t(`settings.part.${shown}`)} />
      {shown === 'details' ? <Details space={space} form={form} isChanged={isChanged} act={act} /> : null}
      {shown === 'access' ? <Rights space={space} grants={grants} act={act} /> : null}
      {shown === 'shortcuts' ? <ShortcutSettings space={space} shortcuts={frame.shortcuts} act={act} /> : null}
      {shown === 'templates' ? <Templates space={space} templates={templates} act={act} /> : null}
      {shown === 'archive' ? <Archive space={space} act={act} /> : null}
    </Frame>
  )
}
