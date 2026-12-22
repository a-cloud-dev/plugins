import { Button, Dialog, FileField, Form, List, ListItem, Row, Stack, Text, useCall, useState } from '@a-cloud/ui'
import { post } from './generated.ts'
import { useText } from './model.ts'

type Result = { created: number; failed: { row: number; message: string }[] }

export function ImportDialog({ projectKey, onClose }: { projectKey: string; onClose: (changed: boolean) => void }) {
  const t = useText()
  const call = useCall()
  const [files, setFiles] = useState<string[]>([])
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [result, setResult] = useState<Result | null>(null)
  const submit = async () => {
    setBusy(true)
    const { data, errors } = await call('post', post(`/${projectKey}/import`), {}, { files })
    setBusy(false)
    setError(Object.values(errors)[0] ?? '')
    if (data !== undefined) setResult(data as Result)
  }
  const close = () => onClose(result !== null && result.created > 0)
  return (
    <Dialog title={t('prj.import.title')} description={t('prj.import.hint')} open onClose={close}>
      {result ? (
        <Stack gap={3}>
          <Text>{t('prj.import.done', { created: result.created, failed: result.failed.length })}</Text>
          <List label={t('prj.import.title')}>
            {result.failed.slice(0, 50).map((entry) => <ListItem key={entry.row} title={t('prj.import.row', entry)} />)}
          </List>
          <Row gap={2} align="end">
            <Button variant="filled" onPress={close}>{t('prj.close')}</Button>
          </Row>
        </Stack>
      ) : (
        <Form error={error} onSubmit={() => void submit()}>
          <FileField label={t('prj.import.file')} accept=".csv,text/csv" onChange={(picked) => setFiles(picked.map((file) => file.id))} />
          <Row gap={2} align="end">
            <Button variant="text" onPress={close}>{t('prj.cancel')}</Button>
            <Button type="submit" variant="filled" disabled={busy || files.length === 0}>{t('prj.import.action')}</Button>
          </Row>
        </Form>
      )}
    </Dialog>
  )
}
