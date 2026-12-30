import { DateField, Row as Line, Select, Stack, TextField, useT } from '@a-cloud/ui'
import type { OwnField } from '../generated.ts'
import { useOwn } from './own.ts'

const LONGEST = 500
const MANY = 12

type Given = { field: OwnField; label?: string; value: string; onChange: (value: string) => void; live?: boolean }

export function OwnInput({ field, label = field.name, value, onChange, live = false }: Given) {
  const t = useT()
  const { read } = useOwn()
  if (field.sort === 'day') return <DateField label={label} value={value} onChange={onChange} />
  if (field.sort === 'truth' || field.sort === 'choice') {
    const all = field.sort === 'truth' ? [{ value: 'yes', label: t('yes') }, { value: 'no', label: t('no') }] : field.choices.map(({ id, name }) => ({ value: String(id), label: name }))
    return <Select label={label} search={all.length > MANY} value={value} options={[{ value: '', label: '–' }, ...all]} onChange={onChange} />
  }
  const error = read(field, value) === null ? t('own.wrong') : undefined
  if (live) return <TextField label={label} value={value} maxLength={LONGEST} error={error} onChange={onChange} />
  return <TextField label={label} value={value} maxLength={LONGEST} onCommit={(next) => (next === value ? undefined : onChange(next))} />
}

export type Trial = { field: number | null; holds: string; least: string; most: string }

export function OwnTrial({ fields, value, onChange, live = false }: { fields: OwnField[]; value: Trial; onChange: (value: Trial) => void; live?: boolean }) {
  const t = useT()
  const askable = fields.filter(({ sort }) => sort !== 'link')
  const field = askable.find(({ id }) => id === value.field)
  const isSpan = field && ['number', 'money', 'day'].includes(field.sort)
  const choose = (next: string) => onChange({ field: next === '' ? null : Number(next), holds: '', least: '', most: '' })
  return (
    <Stack gap={3}>
      <Select label={t('own.field')} search={askable.length > MANY} value={field ? String(field.id) : ''} options={[{ value: '', label: t('own.any') }, ...askable.map(({ id, name }) => ({ value: String(id), label: name }))]} onChange={choose} />
      {field && isSpan ? (
        <Line gap={2} wrap>
          <OwnInput field={field} label={t('from')} value={value.least} live={live} onChange={(least) => onChange({ ...value, least })} />
          <OwnInput field={field} label={t('to')} value={value.most} live={live} onChange={(most) => onChange({ ...value, most })} />
        </Line>
      ) : null}
      {field && !isSpan ? <OwnInput field={field} label={t(field.sort === 'text' ? 'own.holds' : 'own.is')} value={value.holds} live={live} onChange={(holds) => onChange({ ...value, holds })} /> : null}
    </Stack>
  )
}
