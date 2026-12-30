import { PeopleField, useCall, useRef, useState, useT } from '@a-cloud/ui'
import type { GetPath } from '../generated.ts'
import { count, fill, headline, many } from '../shared/format.ts'
import { contactOf, entryOf, once, type Entry, type Suggested } from '../shared/people.ts'
import { inBoxOf } from '../shared/paths.ts'
import type { Contact, Frame } from '../shared/types.ts'

type Props = { frame: Frame; label: string; value: Contact[]; autoFocus?: boolean; error?: string; onChange: (value: Contact[]) => void }

const SHOWN = 100
const GROUP = 'group:'

export function Recipients({ frame, label, value, autoFocus, error, onChange }: Props) {
  const t = useT()
  const call = useCall()
  const [found, setFound] = useState<{ query: string; people: Entry[] }>({ query: '', people: [] })
  const asked = useRef('')
  const groups = useRef(new Set<string>())
  const [lost, setLost] = useState('')
  const search = async (query: string) => {
    asked.current = query
    const { data } = await call('get', inBoxOf(frame, `/suggest?text=${encodeURIComponent(query)}`) as GetPath)
    const people = (data as unknown as Suggested[] | undefined) ?? []
    for (const { group } of people) if (group) groups.current.add(GROUP + group.id)
    if (asked.current === query) setFound({ query, people: people.map(offered) })
  }
  const offered = (one: Suggested): Entry => (one.group ? { id: GROUP + one.group.id, title: headline(one.name), description: many(t, 'group', one.group.count) } : entryOf(one))
  const latest = useRef(value)
  latest.current = value
  const change = async (next: Entry[]) => {
    const group = next.find((one) => !one.typed && groups.current.has(one.id) && !value.some((held) => entryOf(held).id === one.id))
    setLost('')
    if (!group) return onChange([...next.map(contactOf), ...rest])
    const { data } = await call('get', inBoxOf(frame, `/suggest/group?text=${encodeURIComponent(group.id.slice(GROUP.length))}`) as GetPath)
    if (!data) return setLost(t('failed'))
    onChange(once([...latest.current, ...(data as unknown as Contact[])]))
  }
  const rest = value.slice(SHOWN)
  const hint = rest.length > 0 ? fill(t('people.further'), { count: count(t, rest.length) }) : undefined
  return <PeopleField variant="line" label={label} value={value.slice(0, SHOWN).map(entryOf)} hint={hint} found={found} error={error ?? (lost || undefined)} autoFocus={autoFocus} onSearch={(query) => void search(query)} onChange={(next) => void change(next)} />
}
