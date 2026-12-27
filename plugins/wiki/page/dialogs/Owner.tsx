import { Avatar, Button, Dialog, Row, Stack, Text, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import type { PageInfo, Party } from '../shared/types.ts'
import { PeoplePicker } from './PeoplePicker.tsx'

export function Owner({ page, act, onClose }: { page: PageInfo; act: Act; onClose: () => void }) {
  const t = useT()
  const [next, setNext] = useState<Party | null>(null)
  const [failed, setFailed] = useState(false)
  const save = async () => {
    if (next === null) return
    if (await act.run('put', `/pages/${page.id}/owner`, { person: next.id }, fill(t('owner.done'), { name: next.name }))) onClose()
    else setFailed(true)
  }
  return (
    <Dialog title={t('owner.title')} description={t('owner.body')} open onClose={onClose}>
      <Stack gap={3}>
        <Avatar name={next?.name ?? page.owner.name} label={fill(t(next ? 'owner.next' : 'page.owner'), { name: next?.name ?? page.owner.name })} showName />
        <PeoplePicker label={t('owner.pick')} persons without={[{ kind: 'user', id: page.owner.id, name: '' }]} onPick={setNext} />
        {failed && act.message !== '' ? <Text tone="danger">{act.message}</Text> : null}
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button variant="filled" disabled={act.busy || next === null} onPress={() => void save()}>
            {t('owner.save')}
          </Button>
        </Row>
      </Stack>
    </Dialog>
  )
}
