import { Button, Checkbox, Dialog, FileField, Form, List, ListItem, ProgressBar, Row, Section, Stack, Text, useCall, useRef, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { useRefusal } from './act.ts'
import { post } from './generated.ts'
import { useText } from './model.ts'

const SHOWN = 50

type Note = { row: number; message: string }
type Part = { from: number; first: number }
type Result = { created: number; failed: Note[]; notes: Note[]; total: number; next: Part | null }

const NOTHING: Result = { created: 0, failed: [], notes: [], total: 0, next: { from: 0, first: 0 } }

const inOrder = (notes: Note[]) => notes.toSorted((one, other) => one.row - other.row)

const joined = (all: Result, piece: Result): Result => ({ ...piece, created: all.created + piece.created, failed: inOrder([...all.failed, ...piece.failed]), notes: inOrder([...all.notes, ...piece.notes]) })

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

export function ImportDialog({ projectKey, mayAdd, onClose }: { projectKey: string; mayAdd: boolean; onClose: (changed: boolean) => void }) {
  const t = useText()
  const call = useCall()
  const refusal = useRefusal()
  const [files, setFiles] = useState<string[]>([])
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [reached, setReached] = useState(NOTHING)
  const [adding, setAdding] = useState(mayAdd)
  const stopped = useRef(false)
  const isDone = reached.next === null
  const submit = async () => {
    setBusy(true)
    setError('')
    let all = reached
    while (all.next !== null && !stopped.current) {
      const { data, errors } = await call('post', post(`/${projectKey}/import`), { ...all.next, statuses: adding }, { files })
      if (data === undefined) {
        setError(refusal(errors) ?? t('prj.refused'))
        break
      }
      all = joined(all, data as Result)
      setReached(all)
    }
    setBusy(false)
  }
  const choose = (picked: { id: string }[]) => {
    setFiles(picked.map((file) => file.id))
    setReached(NOTHING)
  }
  const close = () => {
    stopped.current = true
    onClose(reached.created > 0)
  }
  return (
    <Dialog title={t('prj.import.title')} description={t('prj.import.hint')} open onClose={close}>
      {isDone ? (
        <Stack gap={3}>
          <Text>{t('prj.import.done', { created: reached.created, failed: reached.failed.length })}</Text>
          <Notes title={t('prj.import.skipped')} notes={reached.failed} />
          <Notes title={t('prj.import.notes')} notes={reached.notes} />
          <Row gap={2} align="end">
            <Button variant="filled" onPress={close}>{t('prj.close')}</Button>
          </Row>
        </Stack>
      ) : (
        <Form error={error} onSubmit={() => void submit()}>
          <FileField label={t('prj.import.file')} accept=".csv,.json,text/csv,application/json" onChange={choose} />
          {mayAdd ? <Checkbox label={t('prj.import.statuses')} checked={adding} onChange={setAdding} /> : null}
          {reached.next !== null && reached.next.from > 0 ? <ProgressBar value={reached.next.from / reached.total} label={t('prj.import.running', { done: reached.next.from, total: reached.total })} /> : null}
          <Buttons label={t(reached.total > 0 && !busy ? 'prj.import.resume' : 'prj.import.action')} disabled={busy || files.length === 0} onClose={close} />
        </Form>
      )}
    </Dialog>
  )
}
