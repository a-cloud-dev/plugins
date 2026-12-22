import { Button, Dialog, Form, Row, Stack, Switch, TextField, useState, useT } from '@a-cloud/ui'

type Props = { busy: boolean; onPublish: (summary: string, notify: boolean) => void; onClose: () => void }

export function PublishNote({ busy, onPublish, onClose }: Props) {
  const t = useT()
  const [summary, setSummary] = useState('')
  const [notify, setNotify] = useState(true)
  return (
    <Dialog title={t('publish.note')} open onClose={onClose}>
      <Form onSubmit={() => onPublish(summary, notify)}>
        <Stack gap={4}>
          <TextField label={t('publish.summary')} hint={t('publish.summary.help')} maxLength={250} autoFocus value={summary} onChange={setSummary} />
          <Switch label={t('publish.notify')} checked={notify} onChange={setNotify} />
          <Row align="end" gap={2}>
            <Button onPress={onClose}>{t('cancel')}</Button>
            <Button type="submit" variant="filled" disabled={busy}>
              {t('publish')}
            </Button>
          </Row>
        </Stack>
      </Form>
    </Dialog>
  )
}
