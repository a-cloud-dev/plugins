import { Button, Callout, DateField, Dialog, Form, Text, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { Buttons } from './ask.tsx'
import { post } from './generated.ts'
import { DAY_SECONDS, dayOf, localDay, useText } from './model.ts'
import { seconds } from './sprint-dialog.tsx'
import type { Sprint } from './types.ts'

const WEEK = 7

export function SprintAgain({ projectKey, sprint }: { projectKey: string; sprint: Sprint }) {
  const t = useText()
  const { act, error } = useAct()
  const now = Date.now() / 1000
  const [open, setOpen] = useState(false)
  const [end, setEnd] = useState(() => (sprint.endsAt !== null && sprint.endsAt > now ? dayOf(sprint.endsAt) : localDay(now + WEEK * DAY_SECONDS)))
  const endsAt = seconds(end)
  const submit = async () => {
    if (endsAt !== null) await act('post', post(`/${projectKey}/sprints`), { sprint: { op: 'reopen', id: sprint.id, endsAt }, back: `/${projectKey}/board` })
  }
  return (
    <>
      <Button variant="outlined" onPress={() => setOpen(true)}>{t('prj.sprint.reopen')}</Button>
      {open ? (
        <Dialog title={t('prj.sprint.reopenTitle', { name: sprint.name })} open onClose={() => setOpen(false)}>
          <Form onSubmit={() => void submit()}>
            <Text>{t('prj.sprint.reopenHint')}</Text>
            <DateField label={t('prj.sprint.ends')} value={end} onChange={setEnd} />
            {error ? <Callout tone="danger">{error}</Callout> : null}
            <Buttons label={t('prj.sprint.reopen')} disabled={endsAt === null || endsAt < (sprint.startsAt ?? 0)} onClose={() => setOpen(false)} />
          </Form>
        </Dialog>
      ) : null}
    </>
  )
}
