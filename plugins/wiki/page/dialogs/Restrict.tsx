import { Button, Dialog, List, ListItem, Row, Section, Stack, Text, useEffect, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { useAsk } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import { Loading } from '../shared/Frame.tsx'
import type { Party } from '../shared/types.ts'
import { PeoplePicker, same } from './PeoplePicker.tsx'

type Held = { view: Party[]; edit: Party[]; inherited: { page: number; title: string | null; kind: string }[] }

function Group({ kind, parties, onChange }: { kind: 'view' | 'edit'; parties: Party[]; onChange: (next: Party[]) => void }) {
  const t = useT()
  return (
    <Section title={t(`restrict.${kind}`)} hint={kind === 'edit' ? t('restrict.editHint') : undefined}>
      <List label={t(`restrict.${kind}`)}>
        {parties.length === 0 ? <ListItem title={t(`restrict.everyone.${kind}`)} leading={[{ kind: 'icon', icon: 'people', label: t('people.everyone') }]} /> : null}
        {parties.map((party) => (
          <ListItem
            key={`${party.kind}:${party.id}`}
            title={party.name}
            leading={[{ kind: 'avatar', name: party.name }]}
            actions={[{ id: 'remove', icon: 'close', label: fill(t('people.remove'), { name: party.name }) }]}
            onAction={() => onChange(parties.filter((other) => !same(party, other)))}
          />
        ))}
      </List>
      <PeoplePicker label={t('people.add')} without={parties} onPick={(party) => onChange([...parties, party])} />
    </Section>
  )
}

export function Restrict({ page, act, onClose }: { page: number; act: Act; onClose: () => void }) {
  const t = useT()
  const { ask, failed } = useAsk()
  const [held, setHeld] = useState<Held | null>(null)
  useEffect(() => {
    void ask<Held | null>(`/pages/${page}/restrictions`, null).then(setHeld)
  }, [page])
  const save = async () => {
    if (held && (await act.run('put', `/pages/${page}/restrictions`, { view: held.view, edit: held.edit }, t('restrict.done')))) onClose()
  }
  return (
    <Dialog title={t('restrict.title')} description={t('restrict.body')} open onClose={onClose}>
      {held ? (
        <Stack gap={4}>
          {held.inherited.map((from) => (
            <Text key={`${from.page}:${from.kind}`} tone="muted">
              {fill(t(`restrict.inherited.${from.kind}`), { title: from.title ?? t('restrict.hidden') })}
            </Text>
          ))}
          <Group kind="view" parties={held.view} onChange={(view) => setHeld({ ...held, view })} />
          <Group kind="edit" parties={held.edit} onChange={(edit) => setHeld({ ...held, edit })} />
          <Row align="end" gap={2}>
            <Button onPress={onClose}>{t('cancel')}</Button>
            <Button variant="filled" disabled={act.busy} onPress={() => void save()}>
              {t('save')}
            </Button>
          </Row>
        </Stack>
      ) : failed ? (
        <Text tone="danger">{t('load.failed')}</Text>
      ) : (
        <Loading />
      )}
    </Dialog>
  )
}
