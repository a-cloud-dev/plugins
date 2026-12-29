import { Dialog, MomentPicker, Row, Stack, Switch, TextField, useState, useT } from '@a-cloud/ui'
import { mornings } from '../shared/clock.ts'

type Props = {
  busy: boolean
  onPublish: (summary: string, notify: boolean) => void
  onPlan: (at: string, summary: string, notify: boolean) => void
  onClose: () => void
}

export function PublishNote({ busy, onPublish, onPlan, onClose }: Props) {
  const t = useT()
  const [summary, setSummary] = useState('')
  const [notify, setNotify] = useState(true)
  const choices = mornings(new Date()).map(({ name, at }) => ({ label: t(`plan.${name}`), at }))
  return (
    <Dialog title={t('publish.note')} open confirm={{ label: t('publish'), disabled: busy }} onConfirm={() => onPublish(summary, notify)} onClose={onClose}>
      <Stack gap={4}>
        <TextField label={t('publish.summary')} hint={t('publish.summary.help')} maxLength={250} value={summary} onChange={setSummary} />
        <Switch label={t('publish.notify')} checked={notify} onChange={setNotify} />
        <Row>
          <MomentPicker label={t('plan.later')} choices={choices} disabled={busy} onChoose={(at) => onPlan(at, summary, notify)} />
        </Row>
      </Stack>
    </Dialog>
  )
}
