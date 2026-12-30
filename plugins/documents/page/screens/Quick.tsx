import { CommandPicker, DateField, Dialog, TextField, useFormat, useState, useT } from '@a-cloud/ui'
import { type Named, type Row, type Shelf } from '../generated.ts'
import { useFields, useKinds, useMoney } from './said.ts'
import type { Browsing } from './useShelf.ts'

export type Quickly = 'sender' | 'kind' | 'date' | 'amount' | 'number' | 'tags'

const NEW = 'new'
const MOST = 499
const PAUSE = 150

type Shown = { field: Quickly; row: Row; shelf: Shelf; browsing: Browsing; onClose: () => void }

function useSet({ field, row, browsing, onClose }: Omit<Shown, 'shelf'>) {
  return async (value: string) => {
    const { change, chosen } = browsing
    const ids = chosen.length > 0 ? chosen.map(Number) : [row.id]
    const done = field === 'tags' ? change('/tags', ids, { tag: value, on: true }) : change('/fields', ids, { fields: { [field]: value } })
    if (await done) onClose()
  }
}

function Typed({ start, ...shown }: Omit<Shown, 'shelf'> & { start: string }) {
  const t = useT()
  const { fill } = useFormat()
  const { field, onClose } = shown
  const [value, setValue] = useState(start)
  const set = useSet(shown)
  const isSeveral = shown.browsing.chosen.length > 1
  return (
    <Dialog title={fill('key.set', { name: t(field) })} open onClose={onClose} confirm={{ label: t('save'), disabled: isSeveral && !value.trim() }} onConfirm={() => void set(value)}>
      {field === 'date' ? <DateField label={t('date')} value={value} onChange={setValue} /> : <TextField label={t(field)} value={value} onChange={setValue} autoFocus />}
    </Dialog>
  )
}

export function Quick({ shelf, ...shown }: Shown) {
  const t = useT()
  const { fill } = useFormat()
  const money = useMoney()
  const { senderOf } = useFields(shelf)
  const { offered } = useKinds()
  const set = useSet(shown)
  const [isNew, setNew] = useState(false)
  const { field, row, onClose } = shown
  const isOne = shown.browsing.chosen.length === 0
  const starts = { date: row.about.dated ? row.date : '', amount: money(row), number: row.about.number ?? '' }
  if (field === 'date' || field === 'amount' || field === 'number') return <Typed {...shown} start={isOne ? starts[field] : ''} />
  if (isNew) return <Typed {...shown} start={field === 'sender' && isOne ? senderOf(row) : ''} />
  const lists: Record<typeof field, Named[]> = { sender: shelf.senders, kind: offered(shelf.kinds), tags: shelf.tags }
  const names = lists[field].slice(0, MOST)
  const choose = (id: string) => (id === NEW ? setTimeout(() => setNew(true), PAUSE) : void set(names.find((one) => String(one.id) === id)?.name ?? ''))
  return <CommandPicker label={fill('key.set', { name: t(field) })} open onClose={onClose} onChoose={choose} options={[{ id: NEW, label: t('key.new') }, ...names.map(({ id, name }) => ({ id: String(id), label: name }))]} />
}
