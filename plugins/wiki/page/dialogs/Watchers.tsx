import { Access, Button, Dialog, List, ListItem, Row, Stack, Text, useEffect, useState, useT } from '@a-cloud/ui'
import { useAsk, type Act } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import { partyOf, useParties, whoOf } from './parties.ts'

type Person = { id: string; name: string }
const MOST_SHOWN = 200

type Found = { page: Person[]; space: Person[]; more: number }

export function Watchers({ page, act, onClose }: { page: number; act: Act; onClose: () => void }) {
  const t = useT()
  const { ask, failed } = useAsk()
  const [found, setFound] = useState<Found | null>(null)
  const [refused, setRefused] = useState(false)
  const search = useParties((who) => who, { persons: true })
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
        {(refused && act.message !== '') || search.failed ? <Text tone="danger">{search.failed ? t('load.failed') : act.message}</Text> : null}
        {found === null ? <Text tone="muted">{t(failed ? 'load.failed' : 'loading')}</Text> : null}
        {found ? (
          <Access
            label={t('watchers.page')}
            entries={watching.slice(0, MOST_SHOWN).map((one) => whoOf({ kind: 'user', ...one }))}
            total={watching.length}
            empty={t('watchers.none')}
            {...(search.found ? { found: search.found } : {})}
            onSearch={search.onSearch}
            onAdd={({ id }) => void set(partyOf({ id }).id, true)}
            onRemove={(id) => void set(partyOf({ id }).id, false)}
          />
        ) : null}
        {found && found.space.length > 0 ? (
          <List label={t('watchers.space')}>
            {found.space.map((one) => (
              <ListItem key={one.id} title={one.name} leading={[{ kind: 'avatar', name: one.name }]} />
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
