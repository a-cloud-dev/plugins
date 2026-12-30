import { Access, Button, Checkbox, Dialog, Row, Section, Stack, Switch, Text, TextField, useAct, useFormat, useFound, useState, useT, type Json } from '@a-cloud/ui'
import { DeedsTold, useDeeds } from '../shared/deeds.tsx'
import { Frame } from '../shared/Frame.tsx'
import type { Settings as SettingsData } from '../shared/types.ts'

type Entry = SettingsData['access']['entries'][number]

const HIDDEN = ['address', 'phone', 'place', 'since', 'deputy']
const EVERYONE = 'everyone'

function Who({ frame, access, set }: Pick<SettingsData, 'frame' | 'access'> & { set: (id: string, role: string | null) => void }) {
  const t = useT()
  const act = useAct()
  const { found, onSearch } = useFound(async (query: string) => {
    const people = await act.ask<Entry[]>('get', `/c/${frame.id}/access?q=${encodeURIComponent(query)}`)
    return people && { query, people: people.map(shown) }
  })
  const shown = (entry: Entry) => ({ id: entry.id, title: entry.id === EVERYONE ? t('everyone') : entry.title || t('someone'), group: entry.group || entry.id === EVERYONE })
  const roles = ['view', 'edit', 'manage'].map((value) => ({ value, label: t(`role.${value}`), description: t(`role.${value}.is`) }))
  return (
    <Access
      label={t('access.now')}
      roles={roles}
      first="view"
      owner={access.owner ? shown(access.owner) : undefined}
      entries={access.entries.map((entry) => ({ ...shown(entry), role: entry.role }))}
      found={found}
      onSearch={onSearch}
      onAdd={({ id, role }) => set(id, role ?? 'view')}
      onRole={({ id, role }) => set(id, role)}
      onRemove={(id) => set(id, null)}
    />
  )
}

function Remove({ frame, onClose }: Pick<SettingsData, 'frame'> & { onClose: () => void }) {
  const t = useT()
  const { fill } = useFormat()
  const act = useAct()
  const [name, setName] = useState('')
  return (
    <Dialog title={fill('chart.delete.title', { name: frame.name })} open onClose={onClose} confirm={{ label: t('chart.delete'), danger: true, disabled: name !== frame.name || act.busy }} onConfirm={() => void act.run('delete', `/c/${frame.id}`, { name })}>
      <Stack gap={3}>
        <Text>{t('chart.delete.is')}</Text>
        <TextField label={t('chart.delete.name')} value={name} autoFocus error={act.message || undefined} onChange={setName} />
      </Stack>
    </Dialog>
  )
}

export function Settings({ frame, leads_edit, own_details, hidden, access }: SettingsData) {
  const t = useT()
  const deeds = useDeeds(frame.id, `/c/${frame.id}/settings`)
  const [isRemoving, setRemoving] = useState(false)
  const values = { name: frame.name, leads_edit, own_details, hidden }
  const put = (path: string, data: Record<string, Json>) => void deeds.act.run('put', path, data)
  const save = (changes: Partial<typeof values>) => put(`/c/${frame.id}/settings`, { ...values, ...changes })
  return (
    <Frame frame={frame} at="settings" readable>
      <Stack gap={6}>
        <Section title={t('settings.general')}>
          <TextField label={t('chart.name')} value={frame.name} maxLength={100} onCommit={(name) => name.trim() !== '' && name !== frame.name && save({ name })} />
        </Section>
        <Section title={t('access')} hint={t('access.hint')}>
          <Who frame={frame} access={access} set={(id, role) => put(`/c/${frame.id}/access`, { id, role })} />
        </Section>
        <Section title={t('settings.edit')}>
          <Switch label={t('settings.leads')} checked={leads_edit} onChange={(on) => save({ leads_edit: on })} />
          <Switch label={t('settings.own')} checked={own_details} onChange={(on) => save({ own_details: on })} />
        </Section>
        <Section title={t('settings.hidden')} hint={t('settings.hidden.hint')}>
          {HIDDEN.map((field) => (
            <Checkbox key={field} label={t(`field.${field}`)} checked={!hidden.includes(field)} onChange={(on) => save({ hidden: on ? hidden.filter((one) => one !== field) : [...hidden, field] })} />
          ))}
        </Section>
        <Section title={t('chart.delete')} hint={t('chart.delete.is')}>
          <Row>
            <Button variant="danger" onPress={() => setRemoving(true)}>
              {t('chart.delete')}
            </Button>
          </Row>
        </Section>
      </Stack>
      {isRemoving ? <Remove frame={frame} onClose={() => setRemoving(false)} /> : null}
      <DeedsTold deeds={deeds} />
    </Frame>
  )
}
