import { Checkbox, DateField, Row as Line, Select, Stack, TextField, useT } from '@a-cloud/ui'
import type { OwnField } from '../generated.ts'
import { useOwn } from './own.ts'
import type { Trial } from './trials.ts'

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

export function OwnTrial({ fields, value, onChange, live = false, blank = false }: { fields: OwnField[]; value: Trial; onChange: (value: Trial) => void; live?: boolean; blank?: boolean }) {
  const t = useT()
  const askable = fields.filter(({ sort }) => blank || sort !== 'link')
  const field = askable.find(({ id }) => id === value.field)
  const isEmpty = value.empty
  const isSpan = field && ['number', 'money', 'day'].includes(field.sort)
  const choose = (next: string) => onChange({ field: next === '' ? null : Number(next), holds: '', least: '', most: '', empty: false })
  return (
    <Stack gap={3}>
      <Select label={t('own.field')} search={askable.length > MANY} value={field ? String(field.id) : ''} options={[{ value: '', label: t('own.any') }, ...askable.map(({ id, name }) => ({ value: String(id), label: name }))]} onChange={choose} />
      {field && isSpan && !isEmpty ? (
        <Line gap={2} wrap>
          <OwnInput field={field} label={t('from')} value={value.least} live={live} onChange={(least) => onChange({ ...value, least })} />
          <OwnInput field={field} label={t('to')} value={value.most} live={live} onChange={(most) => onChange({ ...value, most })} />
        </Line>
      ) : null}
      {field && !isSpan && !isEmpty && field.sort !== 'link' ? <OwnInput field={field} label={t(field.sort === 'text' ? 'own.holds' : 'own.is')} value={value.holds} live={live} onChange={(holds) => onChange({ ...value, holds })} /> : null}
      {field && blank ? <Checkbox label={t('own.empty')} checked={isEmpty} onChange={(empty) => onChange({ field: value.field, holds: '', least: '', most: '', empty })} /> : null}
    </Stack>
  )
}
