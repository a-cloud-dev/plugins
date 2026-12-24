import { Button, Dialog, List, ListItem, Row, Stack, Text, useEffect, useState, useT } from '@a-cloud/ui'
import { useAsk, type Act } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import { PeoplePicker } from './PeoplePicker.tsx'

type Person = { id: string; name: string }
type Found = { page: Person[]; space: Person[]; more: number }

export function Watchers({ page, act, onClose }: { page: number; act: Act; onClose: () => void }) {
  const t = useT()
  const { ask, failed } = useAsk()
  const [found, setFound] = useState<Found | null>(null)
  const [refused, setRefused] = useState(false)
  const load = async () => setFound(await ask<Found | null>(`/pages/${page}/watchers`, null))
  useEffect(() => void load(), [page])
  const set = async (person: string, on: boolean) => {
    setRefused(!(await act.run('put', `/pages/${page}/watchers`, { person, on })))
    await load()
  }
  const watching = found?.page ?? []
  return (
    <Dialog title={t('watchers.title')} description={t('watchers.body')} open onClose={onClose}>
      <Stack gap={3}>
        <PeoplePicker label={t('watchers.add')} persons without={watching.map((one) => ({ kind: 'user', ...one }))} onPick={(party) => void set(party.id, true)} />
        {refused && act.message !== '' ? <Text tone="danger">{act.message}</Text> : null}
        {found === null ? <Text tone="muted">{t(failed ? 'load.failed' : 'loading')}</Text> : null}
        {found ? (
          <List label={t('watchers.page')} empty={t('watchers.none')}>
            {watching.map((one) => (
              <ListItem
                key={one.id}
                title={one.name}
                leading={[{ kind: 'avatar', name: one.name }]}
                actions={[{ id: 'remove', icon: 'close', label: fill(t('people.remove'), { name: one.name }) }]}
                onAction={() => void set(one.id, false)}
              />
            ))}
            {found.space.map((one) => (
              <ListItem key={one.id} title={one.name} description={t('watchers.space')} leading={[{ kind: 'avatar', name: one.name }]} />
            ))}
          </List>
        ) : null}
        {found && found.more > 0 ? <Text tone="muted">{fill(t('watchers.more'), { n: found.more })}</Text> : null}
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('close')}</Button>
        </Row>
      </Stack>
    </Dialog>
  )
}
