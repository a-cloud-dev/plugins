import { Button, Checkbox, Dialog, FileField, Form, ProgressBar, Row, Stack, Text, useCall, useRef, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { useRefusal } from './act.ts'
import { post } from './generated.ts'
import { ImportColumns, isReady, type Found } from './import-columns.tsx'
import { ImportDates, ImportTypes, type DateOrder, type Kind } from './import-asked.tsx'
import { ImportNotes, type Note } from './import-notes.tsx'
import { chosenPeople, ImportPeople } from './import-people.tsx'
import { useText } from './model.ts'
import type { Person } from './types.ts'

type Part = { from: number; first: number }
type Result = { created: number; failed: Note[]; notes: Note[]; total: number; next: Part | null }

const NOTHING: Result = { created: 0, failed: [], notes: [], total: 0, next: { from: 0, first: 0 } }

const chosenFields = (found: Found | null) => (found?.columns ?? []).map(({ title, field }) => ({ title, field }))

const inOrder = (notes: Note[]) => notes.toSorted((one, other) => one.row - other.row)

const joined = (all: Result, piece: Result): Result => ({ ...piece, created: all.created + piece.created, failed: inOrder([...all.failed, ...piece.failed]), notes: inOrder([...all.notes, ...piece.notes]) })

export function ImportDialog({ projectKey, people, mayAdd, onClose }: { projectKey: string; people: Person[]; mayAdd: boolean; onClose: (changed: boolean) => void }) {
  const t = useText()
  const call = useCall()
  const refusal = useRefusal()
  const [files, setFiles] = useState<string[]>([])
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [reached, setReached] = useState(NOTHING)
  const [found, setFound] = useState<Found | null>(null)
  const [given, setGiven] = useState<Record<string, string>>({})
  const [order, setOrder] = useState<DateOrder>('')
  const [example, setExample] = useState('')
  const [types, setTypes] = useState<Kind[]>([])
  const [adding, setAdding] = useState(mayAdd)
  const stopped = useRef(false)
  const asked = useRef(0)
  const isFixed = busy || reached.total > 0
  const isDone = reached.next === null
  const submit = async () => {
    setBusy(true)
    setError('')
    let all = reached
    while (all.next !== null && !stopped.current) {
      const { data, errors } = await call('post', post(`/${projectKey}/import`), { ...all.next, statuses: adding, columns: chosenFields(found), people: chosenPeople(given), types, ...(order === '' ? {} : { dates: order }) }, { files })
      if (data === undefined) {
        setError(refusal(errors) ?? t('prj.refused'))
        break
      }
      all = joined(all, data as Result)
      setReached(all)
    }
    setBusy(false)
  }
  const look = async (chosen: string[], held: Found | null, dates: DateOrder) => {
    asked.current += 1
    const turn = asked.current
    if (chosen.length === 0) return
    const { data, errors } = await call('post', post(`/${projectKey}/import/columns`), { columns: chosenFields(held), types: held === null ? [] : types, ...(dates === '' ? {} : { dates }) }, { files: chosen })
    if (asked.current !== turn) return
    if (data === undefined) return setError(refusal(errors) ?? t('prj.refused'))
    const answer = data as Found
    const next = { ...answer, columns: held?.columns ?? answer.columns }
    setFound(next)
    setTypes(next.types)
    if (next.openDate !== null) setExample(next.openDate)
  }
  const choose = (picked: { id: string }[]) => {
    const chosen = picked.map((file) => file.id)
    setFiles(chosen)
    setReached(NOTHING)
    setFound(null)
    setGiven({})
    setOrder('')
    setExample('')
    setTypes([])
    setError('')
    void look(chosen, null, '')
  }
  const assign = (columns: Found['columns']) => {
    if (found === null) return
    const next = { ...found, columns }
    setFound(next)
    void look(files, next, order)
  }
  const arrange = (dates: DateOrder) => {
    setOrder(dates)
    void look(files, found, dates)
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
          <ImportNotes title={t('prj.import.skipped')} notes={reached.failed} />
          <ImportNotes title={t('prj.import.notes')} notes={reached.notes} />
          <Row gap={2} align="end">
            <Button variant="filled" onPress={close}>{t('prj.close')}</Button>
          </Row>
        </Stack>
      ) : (
        <Form error={error} onSubmit={() => void submit()}>
          <FileField label={t('prj.import.file')} accept=".csv,.json,text/csv,application/json" onChange={choose} />
          <Stack gap={4}>
            {found ? <ImportColumns key={files[0]} found={found} disabled={isFixed} onChange={assign} /> : null}
            <ImportDates example={example} order={order} disabled={isFixed} onChange={arrange} />
            <ImportTypes types={types} disabled={isFixed} onChange={setTypes} />
            {found ? <ImportPeople strangers={found.strangers} people={people} given={given} disabled={isFixed} onChange={setGiven} /> : null}
            {mayAdd ? <Checkbox label={t('prj.import.statuses')} checked={adding} onChange={setAdding} /> : null}
            {found ? <ImportNotes title={t('prj.import.ahead')} notes={found.notes} /> : null}
          </Stack>
          {reached.next !== null && reached.next.from > 0 ? <ProgressBar value={reached.next.from / reached.total} label={t('prj.import.running', { done: reached.next.from, total: reached.total })} /> : null}
          <Buttons label={t(reached.total > 0 && !busy ? 'prj.import.resume' : 'prj.import.action')} disabled={busy || found === null || !isReady(found)} onClose={close} />
        </Form>
      )}
    </Dialog>
  )
}
