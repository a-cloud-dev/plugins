import { Button, DateField, Dialog, Form, Row, Select, Stack, Switch, Text, TextField, useState, useT } from '@a-cloud/ui'
import { asDay, instant, times } from '../shared/clock.ts'

type Props = {
  busy: boolean
  onPublish: (summary: string, notify: boolean) => void
  onPlan: (at: string, summary: string, notify: boolean) => void
  onClose: () => void
}

const TOMORROW = 86_400_000

export function PublishNote({ busy, onPublish, onPlan, onClose }: Props) {
  const t = useT()
  const [summary, setSummary] = useState('')
  const [notify, setNotify] = useState(true)
  const [later, setLater] = useState(false)
  const [day, setDay] = useState(asDay(new Date(Date.now() + TOMORROW)))
  const [time, setTime] = useState('08:00')
  const at = instant(day, time)
  const past = later && (at === null || new Date(at).getTime() <= Date.now())
  const send = () => (later && at !== null ? onPlan(at, summary, notify) : onPublish(summary, notify))
  return (
    <Dialog title={t('publish.note')} open onClose={onClose}>
      <Form onSubmit={send}>
        <Stack gap={4}>
          <TextField label={t('publish.summary')} hint={t('publish.summary.help')} maxLength={250} autoFocus value={summary} onChange={setSummary} />
          <Switch label={t('publish.notify')} checked={notify} onChange={setNotify} />
          <Switch label={t('plan.later')} checked={later} onChange={setLater} />
          {later ? (
            <Row gap={3} wrap>
              <DateField label={t('plan.day')} value={day} onChange={setDay} />
              <Select label={t('plan.time')} value={time} options={times()} onChange={setTime} />
            </Row>
          ) : null}
          {past ? <Text tone="muted">{t('plan.past')}</Text> : null}
          <Row align="end" gap={2}>
            <Button onPress={onClose}>{t('cancel')}</Button>
            <Button type="submit" variant="filled" disabled={busy || past}>
              {t(later ? 'plan.action' : 'publish')}
            </Button>
          </Row>
        </Stack>
      </Form>
    </Dialog>
  )
}
