import { Button, DateField, Row, Select, Stack, TextField, TimeField, type Mark } from '@a-cloud/ui'
import { titleOf } from './own-columns.ts'
import { Several } from './several.tsx'
import { EMPTY, decimal, numberOf, useText } from './model.ts'
import { firsts, joined, pairOf, seconds } from './pairs.ts'
import type { OwnField, Person } from './types.ts'

export type OwnValue = string | number | string[] | null
export const TYPED: readonly string[] = ['text', 'number', 'url', 'paragraph']

type OwnInputProps = { field: OwnField; value: unknown; people: Person[]; disabled?: boolean; onChange: (value: OwnValue) => void }
type Choice = { value: string; label: string; mark?: Mark }

const MANY = 12
const two = (value: number) => String(value).padStart(2, '0')

export function localMoment(value: string): { day: string; time: string } {
  const at = new Date(`${value}:00Z`)
  if (value === '' || Number.isNaN(at.getTime())) return { day: '', time: '' }
  return { day: `${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())}`, time: `${two(at.getHours())}:${two(at.getMinutes())}` }
}

export function momentOf(day: string, time: string): string | null {
  const at = new Date(`${day}T${time || '00:00'}:00`)
  return day === '' || Number.isNaN(at.getTime()) ? null : at.toISOString().slice(0, 16)
}

function MomentInput({ label, value, disabled, onChange }: { label: string; value: string; disabled: boolean; onChange: (value: OwnValue) => void }) {
  const t = useText()
  const { day, time } = localMoment(value)
  return (
    <Stack gap={1}>
      <DateField label={label} disabled={disabled} value={day} onChange={(next) => onChange(momentOf(next, time))} />
      <TimeField label={t('prj.field.timeOf', { name: label })} disabled={disabled || day === ''} value={time} onChange={(next) => onChange(momentOf(day, next))} />
    </Stack>
  )
}

function PairInput({ field: { name: label, options }, value, disabled, onChange }: { field: OwnField; value: string; disabled: boolean; onChange: (value: OwnValue) => void }) {
  const t = useText()
  const { first, second } = pairOf(value)
  const below = seconds(options, first)
  const chosen = (names: string[], held: string) => [{ value: '', label: EMPTY }, ...(held === '' || names.includes(held) ? names : [...names, held]).map((name) => ({ value: name, label: name }))]
  return (
    <Stack gap={1}>
      <Select label={label} disabled={disabled} search={firsts(options).length > MANY} value={first} options={chosen(firsts(options), first)} onChange={(next) => onChange(next === '' ? null : next)} />
      {below.length > 0 || second !== '' ? <Select label={t('prj.field.below', { name: label, first })} disabled={disabled} search={below.length > MANY} value={second} options={chosen(below, second)} onChange={(next) => onChange(joined(first, next))} /> : null}
    </Stack>
  )
}

function choicesOf({ kind, options }: OwnField, people: Person[]): Choice[] {
  if (kind !== 'user' && kind !== 'people') return options.map((option) => ({ value: option, label: option }))
  return people.map((person) => ({ value: person.id, label: person.name, mark: { kind: 'avatar', name: person.name } as const }))
}

export function OwnInput({ field, value, people, disabled = false, onChange }: OwnInputProps) {
  const t = useText()
  const { kind } = field
  const label = titleOf(field)
  const text = value === undefined || value === null ? '' : typeof value === 'number' ? decimal(value, t) : String(value)
  const plain = (next: string) => onChange(next.trim() === '' ? null : next.trim())
  const choices = choicesOf(field, people)
  const unknown = (held: string[]) => held.filter((one) => one !== '' && !choices.some((choice) => choice.value === one)).map((one) => ({ value: one, label: kind === 'user' || kind === 'people' ? t('prj.deletedUser') : one }))
  if (kind === 'date') return <DateField label={label} disabled={disabled} value={text} onChange={plain} />
  if (kind === 'moment') return <MomentInput label={label} disabled={disabled} value={text} onChange={onChange} />
  if (kind === 'cascade') return <PairInput field={field} disabled={disabled} value={text} onChange={onChange} />
  if (kind === 'multiselect' || kind === 'people') {
    const values = Array.isArray(value) ? value.map(String) : []
    return <Several label={label} disabled={disabled} values={values} options={[...choices, ...unknown(values)]} onChange={(next) => onChange(next.length === 0 ? null : next)} />
  }
  if (kind === 'select' || kind === 'user') {
    return <Select label={label} disabled={disabled} search={choices.length > MANY} value={text} options={[{ value: '', label: EMPTY }, ...choices, ...unknown([text])]} onChange={plain} />
  }
  if (kind === 'paragraph') return <TextField label={label} multiline maxLength={10000} value={text} placeholder="—" disabled={disabled} onCommit={plain} />
  const commit = (next: string) => (kind === 'number' ? onChange(numberOf(next)) : plain(next))
  const line = <TextField label={label} value={text} placeholder={kind === 'url' ? 'https://' : EMPTY} maxLength={2000} disabled={disabled} onCommit={commit} />
  if (kind !== 'url' || !/^https?:\/\//.test(text)) return line
  return (
    <Stack gap={1}>
      {line}
      <Row><Button variant="text" to={text as `https://${string}`}>{t('prj.field.open')}</Button></Row>
    </Stack>
  )
}
