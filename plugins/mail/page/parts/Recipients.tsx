import { PeopleField, useCall, useRef, useState, useT } from '@a-cloud/ui'
import type { GetPath } from '../generated.ts'
import { count, fill } from '../shared/format.ts'
import { contactOf, entryOf, type Entry } from '../shared/people.ts'
import { inBoxOf } from '../shared/paths.ts'
import type { Contact, Frame } from '../shared/types.ts'

type Props = { frame: Frame; label: string; value: Contact[]; autoFocus?: boolean; error?: string; onChange: (value: Contact[]) => void }

const SHOWN = 100

export function Recipients({ frame, label, value, autoFocus, error, onChange }: Props) {
  const t = useT()
  const call = useCall()
  const [found, setFound] = useState<{ query: string; people: Entry[] }>({ query: '', people: [] })
  const asked = useRef('')
  const search = async (query: string) => {
    asked.current = query
    const { data } = await call('get', inBoxOf(frame, `/suggest?text=${encodeURIComponent(query)}`) as GetPath)
    const people = (data as unknown as Contact[] | undefined) ?? []
    if (asked.current === query) setFound({ query, people: people.map(entryOf) })
  }
  const rest = value.slice(SHOWN)
  const hint = rest.length > 0 ? fill(t('people.further'), { count: count(t, rest.length) }) : undefined
  return <PeopleField variant="line" label={label} value={value.slice(0, SHOWN).map(entryOf)} hint={hint} found={found} error={error} autoFocus={autoFocus} onSearch={(query) => void search(query)} onChange={(next) => onChange([...next.map(contactOf), ...rest])} />
}
