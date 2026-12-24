import { PeopleField, useCall, useRef, useState } from '@a-cloud/ui'
import type { GetPath } from '../generated.ts'
import { contactOf, entryOf, type Entry } from '../shared/people.ts'
import type { Contact } from '../shared/types.ts'

type Props = { label: string; value: Contact[]; autoFocus?: boolean; error?: string; onChange: (value: Contact[]) => void }

export function Recipients({ label, value, autoFocus, error, onChange }: Props) {
  const call = useCall()
  const [found, setFound] = useState<{ query: string; people: Entry[] }>({ query: '', people: [] })
  const asked = useRef('')
  const search = async (query: string) => {
    asked.current = query
    const { data } = await call('get', `/suggest?text=${encodeURIComponent(query)}` as GetPath)
    const people = (data as unknown as Contact[] | undefined) ?? []
    if (asked.current === query) setFound({ query, people: people.map(entryOf) })
  }
  return <PeopleField variant="line" label={label} value={value.map(entryOf)} found={found} error={error} autoFocus={autoFocus} onSearch={(query) => void search(query)} onChange={(next) => onChange(next.map(contactOf))} />
}
