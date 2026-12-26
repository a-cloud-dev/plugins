import { Button, Dialog, Row, Text, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import type { Act } from '../shared/act.ts'

export type Ending = { room: string; title: string }

export function CancelMeeting({ ending, act, onClose }: { ending: Ending; act: Act; onClose: () => void }) {
  const t = useT()
  const [busy, setBusy] = useState(false)
  const cancel = async () => {
    setBusy(true)
    await act.run(post(`/c/${ending.room}/cancel`), {}, t('meeting.cancelled'))
    onClose()
  }
  return (
    <Dialog title={t('meeting.cancelSure').replace('{title}', ending.title)} open onClose={onClose}>
      <Text>{t('meeting.cancelAbout')}</Text>
      <Row align="end" gap={2}>
        <Button onPress={onClose}>{t('meeting.keep')}</Button>
        <Button variant="danger" disabled={busy} onPress={() => void cancel()}>{t('meeting.cancel')}</Button>
      </Row>
    </Dialog>
  )
}
