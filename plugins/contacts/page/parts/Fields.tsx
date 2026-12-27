import { Row, Stack, TextField, useT } from '@a-cloud/ui'
import type { Extra } from '../shared/draft.ts'
import type { Fields } from '../shared/types.ts'
import { Addresses } from './Addresses.tsx'
import { DateRows, DayField } from './Dates.tsx'
import { Rows, type ListName } from './Rows.tsx'

type Set = (changes: Partial<Fields>) => void
type Plain = { [K in keyof Fields]: Fields[K] extends string ? K : never }[keyof Fields]
type Props = { fields: Fields; extras: Extra[]; fresh: boolean; newest?: Extra; onChange: Set }

const LISTS: Record<ListName, string> = { emails: 'field.email', phones: 'field.phone', sites: 'field.site', chats: 'field.chat', relations: 'field.relation', custom: 'field.custom' }

export function FieldSet({ fields, extras, fresh, newest, onChange }: Props) {
  const t = useT()
  const text = (name: Plain, label: string, autoFocus = false) => <TextField label={t(label)} value={fields[name]} maxLength={1024} autoFocus={autoFocus} onChange={(value) => onChange({ [name]: value })} />
  const list = (name: ListName) => <Rows name={name} isNew={newest === name} label={t(LISTS[name])} entries={fields[name]} onChange={(entries) => onChange({ [name]: entries })} />
  const has = (extra: Extra) => extras.includes(extra)
  return (
    <Stack gap={3}>
      {has('names') ? text('prefix', 'field.prefix', newest === 'names') : null}
      <Row gap={2} align="start">
        <Stack>{text('given', 'field.given', fresh)}</Stack>
        {has('names') ? <Stack>{text('middle', 'field.middle')}</Stack> : null}
        <Stack>{text('family', 'field.family')}</Stack>
      </Row>
      {has('names') ? text('suffix', 'field.suffix') : null}
      {has('phonetic') ? (
        <Row gap={2} align="start">
          <Stack>{text('phonetic_given', 'field.phonetic_given', newest === 'phonetic')}</Stack>
          <Stack>{text('phonetic_family', 'field.phonetic_family')}</Stack>
        </Row>
      ) : null}
      {has('nickname') ? text('nickname', 'field.nickname', newest === 'nickname') : null}
      {has('file_as') ? text('file_as', 'field.file_as', newest === 'file_as') : null}
      <Row gap={2} align="start">
        <Stack>{text('company', 'field.company')}</Stack>
        <Stack>{text('job', 'field.job')}</Stack>
      </Row>
      {has('department') ? text('department', 'field.department', newest === 'department') : null}
      {list('emails')}
      {list('phones')}
      <Addresses entries={fields.addresses} onChange={(addresses) => onChange({ addresses })} />
      <DayField label={t('field.birthday')} value={fields.birthday} onChange={(birthday) => onChange({ birthday })} />
      {has('dates') ? <DateRows entries={fields.dates} onChange={(dates) => onChange({ dates })} /> : null}
      {has('sites') ? list('sites') : null}
      {has('chats') ? list('chats') : null}
      {has('relations') ? list('relations') : null}
      {has('custom') ? list('custom') : null}
      <TextField label={t('field.notes')} multiline value={fields.notes} onChange={(notes) => onChange({ notes })} />
    </Stack>
  )
}
