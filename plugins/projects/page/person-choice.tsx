import { Button, PeopleField, Row, Stack, useState } from '@a-cloud/ui'
import { assignable, useText } from './model.ts'
import { matching } from './people-choice.tsx'
import type { Person } from './types.ts'

type PersonChoiceProps = { label: string; people: readonly Person[]; me: string; value: string; name?: string | null; placeholder?: string; disabled?: boolean; required?: boolean; onChange: (person: string) => void }

export function PersonChoice({ label, people, me, value, name, placeholder, disabled = false, required = false, onChange }: PersonChoiceProps) {
  const t = useText()
  const [query, setQuery] = useState<string | null>(null)
  const chosen = value === '' ? [] : [{ id: value, title: people.find((person) => person.id === value)?.name || name || t('prj.deletedUser') }]
  const offered = matching(assignable(people, me), query ?? '', [value]).map((person) => ({ id: person.id, title: person.name || t('prj.deletedUser'), ...(person.id === me ? { description: t('prj.narrow.me') } : {}) }))
  const change = (next: { id: string; typed?: boolean }[]) => {
    const person = next.find((entry) => !entry.typed)?.id ?? ''
    if (person !== value && !(required && person === '')) onChange(person)
  }
  return <PeopleField label={label} most={1} suggestedOnly disabled={disabled} {...(placeholder ? { placeholder } : {})} value={chosen} {...(query === null ? {} : { found: { query, people: offered } })} onSearch={setQuery} onChange={change} />
}

export function AssigneeChoice({ wide = false, ...props }: Omit<PersonChoiceProps, 'required'> & { wide?: boolean }) {
  const t = useText()
  const { people, me, value, disabled = false, onChange } = props
  const canTake = !disabled && value !== me && people.some((person) => person.id === me)
  const field = <PersonChoice {...props} />
  const take = canTake ? <Button variant="text" onPress={() => onChange(me)}>{t('prj.issue.assignMe')}</Button> : null
  return wide ? <Row gap={2} cross="end">{field}{take}</Row> : <Stack gap={1}>{field}{take}</Stack>
}
