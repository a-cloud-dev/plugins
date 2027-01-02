import { DateField, Dialog, Select, Stack, TextField, useState, useT } from '@a-cloud/ui'
import type { Shelf } from '../generated.ts'
import { OwnInput } from './OwnInput.tsx'
import { useOwn } from './own.ts'
import type { Browsing } from './useShelf.ts'

export const WAYS = [
  { what: 'sender', icon: 'people', label: 'set.sender' },
  { what: 'kind', icon: 'note', label: 'set.kind' },
  { what: 'date', icon: 'calendar', label: 'set.date' },
  { what: 'amount', icon: 'edit', label: 'set.amount' },
  { what: 'number', icon: 'edit', label: 'set.number' },
] as const

export type What = (typeof WAYS)[number]['what'] | 'tag' | 'untag'

type Shown = { shelf: Shelf; browsing: Browsing; onClose: () => void }

const LABELS = { tag: 'tag.add', untag: 'tag.drop', sender: 'set.sender', kind: 'set.kind', date: 'set.date', amount: 'set.amount', number: 'set.number' } as const

export function Setting({ what, shelf, browsing, onClose }: Shown & { what: What }) {
  const t = useT()
  const ids = browsing.chosen.map(Number)
  const held = new Set(shelf.rows.filter(({ id }) => ids.includes(id)).flatMap(({ tags }) => tags))
  const tags = shelf.tags.filter(({ id }) => held.has(id))
  const [value, setValue] = useState(what === 'untag' ? (tags[0]?.name ?? '') : '')
  const set = async () => {
    const isTag = what === 'tag' || what === 'untag'
    const done = isTag ? browsing.change('/tags', ids, { tag: value, on: what === 'tag' }) : browsing.change('/fields', ids, { fields: { [what]: value } })
    if (await done) onClose()
  }
  return (
    <Dialog title={t(LABELS[what])} open onClose={onClose} confirm={{ label: t('save'), disabled: !value.trim() }} onConfirm={() => void set()}>
      {what === 'date' ? (
        <DateField label={t('date')} value={value} onChange={setValue} />
      ) : what === 'untag' ? (
        <Select label={t('tag')} search={tags.length > 12} value={value} options={tags.map(({ name }) => ({ value: name, label: name }))} onChange={setValue} />
      ) : (
        <TextField label={t(what === 'amount' || what === 'number' ? what : 'set.name')} value={value} onChange={setValue} autoFocus />
      )}
    </Dialog>
  )
}

export function OwnSetting({ shelf, browsing, onClose }: Shown) {
  const t = useT()
  const { read } = useOwn()
  const fields = shelf.fields.filter(({ sort }) => sort !== 'link')
  const [id, setId] = useState(fields[0]?.id)
  const [value, setValue] = useState('')
  const field = fields.find((one) => one.id === id)
  const text = read(field, value)
  const set = async () => {
    if (await browsing.change('/values', browsing.chosen.map(Number), { field: id ?? 0, text: text ?? '' })) onClose()
  }
  const choose = (next: string) => {
    setId(Number(next))
    setValue('')
  }
  return (
    <Dialog title={t('set.own')} open onClose={onClose} confirm={{ label: t('save'), disabled: !text?.trim() }} onConfirm={() => void set()}>
      <Stack gap={3}>
        <Select label={t('own.field')} value={String(id)} options={fields.map((one) => ({ value: String(one.id), label: one.name }))} onChange={choose} />
        {field ? <OwnInput live field={field} label={t('own.is')} value={value} onChange={setValue} /> : null}
      </Stack>
    </Dialog>
  )
}
