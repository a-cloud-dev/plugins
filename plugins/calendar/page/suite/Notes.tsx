import { Button, Callout, Dialog, FileLink, Row, useT } from '@a-cloud/ui'
import { useEnv } from '@/state/env'

type NotesProps = { isEmpty: boolean; isFailed: boolean; onCreate: () => void; onAdd: () => void; onClose: () => void; onRetry: () => void }

export function Notes({ isEmpty, isFailed, onCreate, onAdd, onClose, onRetry }: NotesProps) {
  const t = useT()
  const env = useEnv()
  return (
    <>
      {isEmpty ? (
        <Callout tone="info" title={env.t('cal.welcome')}>
          <Row gap={2}>
            <Button variant="filled" onPress={onCreate}>{t('cal.create')}</Button>
            <Button onPress={onAdd}>{t('cal.calendar')}</Button>
            <Button variant="text" onPress={onClose}>{t('cal.close')}</Button>
          </Row>
        </Callout>
      ) : null}
      {isFailed ? (
        <Callout tone="danger" title={env.t('cal.load.failed')}>
          <Button onPress={onRetry}>{env.t('cal.load.retry')}</Button>
        </Callout>
      ) : null}
    </>
  )
}

export function Exported({ open, onClose }: { open: boolean; onClose: () => void }) {
  const t = useT()
  return (
    <Dialog title={t('cal.export.ready')} open={open} onClose={onClose}>
      <Row align="end" gap={2}>
        <Button onPress={onClose}>{t('cal.close')}</Button>
        <FileLink label={t('cal.export.save')} file="export" variant="filled" />
      </Row>
    </Dialog>
  )
}
