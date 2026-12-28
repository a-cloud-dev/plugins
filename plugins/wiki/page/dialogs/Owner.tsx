import { Avatar, Button, Dialog, PeopleField, Row, Stack, Text, useState, useT, type Person } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import type { PageInfo } from '../shared/types.ts'
import { chipOf, keyOf, partyOf, useParties } from './parties.ts'

export function Owner({ page, act, onClose }: { page: PageInfo; act: Act; onClose: () => void }) {
  const t = useT()
  const [next, setNext] = useState<Person | null>(null)
  const [failed, setFailed] = useState(false)
  const search = useParties(chipOf, { persons: true, without: [keyOf({ kind: 'user', id: page.owner.id })] })
  const save = async () => {
    if (next === null || next.typed) return
    if (await act.run('put', `/pages/${page.id}/owner`, { person: partyOf(next).id }, fill(t('owner.done'), { name: next.title }))) onClose()
    else setFailed(true)
  }
  return (
    <Dialog title={t('owner.title')} description={t('owner.body')} open onClose={onClose}>
      <Stack gap={3}>
        <Avatar name={page.owner.name} label={fill(t('page.owner'), { name: page.owner.name })} showName />
        <PeopleField label={t('owner.pick')} value={next ? [next] : []} suggestedOnly autoFocus {...(search.found ? { found: search.found } : {})} {...(search.failed ? { error: t('load.failed') } : {})} onSearch={search.onSearch} onChange={(chosen) => setNext(chosen.at(-1) ?? null)} />
        {failed && act.message !== '' ? <Text tone="danger">{act.message}</Text> : null}
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button variant="filled" disabled={act.busy || next === null || next.typed === true} onPress={() => void save()}>
            {t('owner.save')}
          </Button>
        </Row>
      </Stack>
    </Dialog>
  )
}
