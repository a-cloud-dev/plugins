import { DateField, MultiSelectField, Select, TextField } from '@a-cloud/ui'
import { decimal, numberOf, useText } from './model.ts'
import type { OwnField, Person } from './types.ts'

export type OwnValue = string | number | string[] | null

type OwnInputProps = { field: OwnField; value: unknown; people: Person[]; disabled?: boolean; onChange: (value: OwnValue) => void }

export function OwnInput({ field, value, people, disabled = false, onChange }: OwnInputProps) {
  const t = useText()
  const { name: label, kind } = field
  const text = value === undefined || value === null ? '' : typeof value === 'number' ? decimal(value, t) : String(value)
  const plain = (next: string) => onChange(next.trim() === '' ? null : next)
  if (kind === 'date') return <DateField label={label} disabled={disabled} value={text} onChange={plain} />
  if (kind === 'multiselect') {
    const values = Array.isArray(value) ? value.map(String) : []
    return <MultiSelectField label={label} disabled={disabled} values={values} options={field.options.map((option) => ({ value: option, label: option }))} onChange={(next) => onChange(next.length === 0 ? null : next)} />
  }
  if (kind === 'select' || kind === 'user') {
    const options = kind === 'user' ? people.map((person) => ({ value: person.id, label: person.name, mark: { kind: 'avatar', name: person.name } as const })) : field.options.map((option) => ({ value: option, label: option }))
    const gone = text === '' || options.some((option) => option.value === text) ? [] : [{ value: text, label: kind === 'user' ? t('prj.deletedUser') : text }]
    return <Select label={label} disabled={disabled} search={options.length > 12} value={text} options={[{ value: '', label: '—' }, ...options, ...gone]} onChange={plain} />
  }
  const commit = (next: string) => (kind === 'number' ? onChange(numberOf(next)) : plain(next))
  return <TextField label={label} value={text} placeholder="—" disabled={disabled} onCommit={commit} />
}
