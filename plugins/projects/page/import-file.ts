import { useCall, useRef, useState } from '@a-cloud/ui'
import { useRefusal } from './act.ts'
import { post } from './generated.ts'
import type { DateOrder, Kind } from './import-asked.tsx'
import type { Found } from './import-columns.tsx'
import { chosenPeople } from './import-people.tsx'
import { chosenStages, type Sent } from './import-stages.tsx'
import { useText } from './model.ts'

const chosenFields = (found: Found | null) => (found?.columns ?? []).map(({ title, field }) => ({ title, field }))

export const newRows = ({ rows, known, failed }: Found) => rows - known - failed.length

export function useImportFile(projectKey: string, mayAdd: boolean) {
  const t = useText()
  const call = useCall()
  const refusal = useRefusal()
  const [files, setFiles] = useState<string[]>([])
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [found, setFound] = useState<Found | null>(null)
  const [given, setGiven] = useState<Record<string, string>>({})
  const [sent, setSent] = useState<Sent>({})
  const [order, setOrder] = useState<DateOrder>('')
  const [example, setExample] = useState('')
  const [types, setTypes] = useState<Kind[]>([])
  const [adding, setAdding] = useState(mayAdd)
  const asked = useRef(0)
  const dated = (dates: DateOrder) => (dates === '' ? {} : { dates })
  const look = async (chosen: string[], held: Found | null, dates: DateOrder) => {
    asked.current += 1
    const turn = asked.current
    if (chosen.length === 0) return
    const { data, errors } = await call('post', post(`/${projectKey}/import/columns`), { columns: chosenFields(held), types: held === null ? [] : types, ...dated(dates) }, { files: chosen })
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
    setFound(null)
    setGiven({})
    setSent({})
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
  const begin = async () => {
    setBusy(true)
    setError('')
    const stages = chosenStages(found?.statuses ?? [], sent, adding)
    const { data, errors } = await call('post', post(`/${projectKey}/import`), { statuses: adding, columns: chosenFields(found), people: chosenPeople(given), types, stages, ...dated(order) }, { files })
    setBusy(false)
    if (data === undefined) setError(refusal(errors) ?? t('prj.refused'))
    return data !== undefined
  }
  return { files, error, busy, found, given, sent, order, example, types, adding, choose, assign, arrange, begin, setGiven, setSent, setTypes, setAdding }
}
