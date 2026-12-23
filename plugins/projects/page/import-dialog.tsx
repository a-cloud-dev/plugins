import { Button, Dialog, FileField, Form, List, ListItem, Row, Section, Stack, Text, useCall, useState } from '@a-cloud/ui'
import { useRefusal } from './act.ts'
import { post } from './generated.ts'
import { useText } from './model.ts'

const SHOWN = 50

type Note = { row: number; message: string }
type Result = { created: number; failed: Note[]; notes: Note[] }

function Notes({ title, notes }: { title: string; notes: Note[] }) {
  const t = useText()
  if (notes.length === 0) return null
  return (
    <Section title={title}>
      <List label={title}>
        {notes.slice(0, SHOWN).map((entry, index) => <ListItem key={index} title={t('prj.import.row', entry)} />)}
        {notes.length > SHOWN ? <ListItem title={t('prj.import.more', { n: notes.length - SHOWN })} /> : null}
      </List>
    </Section>
  )
}

export function ImportDialog({ projectKey, onClose }: { projectKey: string; onClose: (changed: boolean) => void }) {
  const t = useText()
  const call = useCall()
  const refusal = useRefusal()
  const [files, setFiles] = useState<string[]>([])
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [result, setResult] = useState<Result | null>(null)
  const submit = async () => {
    setBusy(true)
    const { data, errors } = await call('post', post(`/${projectKey}/import`), {}, { files })
    setBusy(false)
    setError(refusal(errors) ?? '')
    if (data !== undefined) setResult(data as Result)
  }
  const close = () => onClose(result !== null && result.created > 0)
  return (
    <Dialog title={t('prj.import.title')} description={t('prj.import.hint')} open onClose={close}>
      {result ? (
        <Stack gap={3}>
          <Text>{t('prj.import.done', { created: result.created, failed: result.failed.length })}</Text>
          <Notes title={t('prj.import.skipped')} notes={result.failed} />
          <Notes title={t('prj.import.notes')} notes={result.notes} />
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
