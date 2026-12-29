import type { ReactNode } from 'react'
import { DateField, IconButton, MultiSelectField, Properties, Property, Row as Line, StatusChip, Text, TextField, useT } from '@a-cloud/ui'
import { post, type Field, type Named, type Row, type Shelf } from '../generated.ts'
import { isProposed, useFields, useMoney } from './said.ts'
import type { Browsing } from './useShelf.ts'

type One = { label: string; value: number | null; proposed?: string; options: Named[]; onName: (name: string) => void }
type Changed = { sender?: string; kind?: string; date?: string; amount?: string; number?: string }

export const optionsOf = (names: Named[]) => names.map(({ id, name }) => ({ value: String(id), label: name }))

const NEW = 'new'

export function OneOf({ label, value, proposed = '', options, onName }: One) {
  const isNew = value === null && proposed !== ''
  const chosen = isNew ? [NEW] : value === null ? [] : [String(value)]
  const all = [...(isNew ? [{ value: NEW, label: proposed }] : []), ...optionsOf(options)]
  const change = (values: readonly string[]) => {
    const next = values.find((one) => !chosen.includes(one))
    onName(options.find(({ id }) => String(id) === next)?.name ?? '')
  }
  return <MultiSelectField label={label} values={chosen} options={all} onChange={change} onCreate={onName} />
}

function Proposed({ row, field, onConfirm, children }: { row: Row; field: Field; onConfirm: () => void; children: ReactNode }) {
  const t = useT()
  const label = t(field)
  const isDoubted = row.about.doubted.includes(field)
  if (!isProposed(row, field)) return <Property label={label}>{children}</Property>
  return (
    <Property label={label}>
      <Line gap={1} wrap>
        {children}
        <StatusChip label={t(isDoubted ? 'proposed.doubted' : 'proposed')} signal={isDoubted ? 'amber' : 'indigo'} />
        <IconButton icon="check" label={`${label}: ${t('confirm')}`} onPress={onConfirm} />
      </Line>
    </Property>
  )
}

export function Fields({ row, shelf, browsing }: { row: Row; shelf: Shelf; browsing: Browsing }) {
  const t = useT()
  const money = useMoney()
  const { senderOf, kindOf } = useFields(shelf)
  const { act } = browsing
  const { about } = row
  const ids = [row.id]
  const set = (fields: Changed) => void act.run('post', post('/fields'), { ids, fields })
  const tag = (name: string, on: boolean) => void act.run('post', post('/tags'), { ids, tag: name, on })
  const maybe = shelf.tags.filter(({ id }) => about.maybe.includes(id) && !row.tags.includes(id))
  const values = [...row.tags, ...maybe.map(({ id }) => id)].map(String)
  const change = (next: readonly string[]) => {
    for (const { id, name } of shelf.tags) {
      const isOn = next.includes(String(id))
      if (isOn !== values.includes(String(id))) tag(name, isOn)
    }
  }
  const amount = money(row)
  return (
    <Properties>
      <Proposed row={row} field="sender" onConfirm={() => set({ sender: senderOf(row) })}>
        <OneOf label={t('sender')} value={row.sender} proposed={about.named ?? ''} options={shelf.senders} onName={(sender) => set({ sender })} />
      </Proposed>
      <Proposed row={row} field="kind" onConfirm={() => set({ kind: kindOf(row) })}>
        <OneOf label={t('kind')} value={row.kind} proposed={row.kind === null ? kindOf(row) : ''} options={shelf.kinds} onName={(kind) => set({ kind })} />
      </Proposed>
      <Proposed row={row} field="date" onConfirm={() => set({ date: row.date })}>
        <DateField label={t('date')} value={row.date} onChange={(date) => set({ date })} />
      </Proposed>
      <Proposed row={row} field="amount" onConfirm={() => set({ amount })}>
        <TextField label={t('amount')} value={amount} onCommit={(next) => (next === amount ? undefined : set({ amount: next }))} />
      </Proposed>
      <Proposed row={row} field="number" onConfirm={() => set({ number: about.number ?? '' })}>
        <TextField label={t('number')} value={about.number ?? ''} onCommit={(number) => (number === (about.number ?? '') ? undefined : set({ number }))} />
      </Proposed>
      <Proposed row={row} field="tags" onConfirm={() => maybe.forEach(({ name }) => tag(name, true))}>
        <MultiSelectField label={t('tags')} values={values} options={optionsOf(shelf.tags)} onChange={change} onCreate={(name) => tag(name, true)} />
      </Proposed>
      <Property label={t('pages')}><Text>{String(row.pages)}</Text></Property>
    </Properties>
  )
}
