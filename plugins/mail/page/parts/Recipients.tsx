import { PeopleField, useCall, useEffect, useRef, useState, useT } from '@a-cloud/ui'
import type { GetPath } from '../generated.ts'
import { count, fill, headline, many } from '../shared/format.ts'
import { contactOf, entryOf, groupKey, groupOf, once, type Entry, type Suggested } from '../shared/people.ts'
import { inBoxOf } from '../shared/paths.ts'
import type { Contact, Frame } from '../shared/types.ts'

type Props = { frame: Frame; label: string; value: Contact[]; autoFocus?: boolean; error?: string; onChange: (value: Contact[]) => void }

const SHOWN = 100

export function Recipients({ frame, label, value, autoFocus, error, onChange }: Props) {
  const t = useT()
  const call = useCall()
  const [found, setFound] = useState<{ query: string; people: Entry[] }>({ query: '', people: [] })
  const asked = useRef('')
  const [lost, setLost] = useState('')
  const offered = (one: Suggested): Entry => (one.group ? { id: groupKey(one.group.id), title: headline(one.name), description: many(t, 'group', one.group.count) } : entryOf(one))
  const search = async (query: string) => {
    asked.current = query
    const { data } = await call('get', inBoxOf(frame, `/suggest?text=${encodeURIComponent(query)}`) as GetPath)
    const people = (data as unknown as Suggested[] | undefined) ?? []
    if (asked.current === query) setFound({ query, people: people.map(offered) })
  }
  const latest = useRef({ value, onChange })
  latest.current = { value, onChange }
  const waiting = value.find((one) => groupOf(one) !== '')?.address ?? ''
  useEffect(() => {
    if (waiting === '') return
    let isHere = true
    const add = async () => {
      const { data } = await call('get', inBoxOf(frame, `/suggest/group?text=${encodeURIComponent(groupOf({ name: '', address: waiting }))}`) as GetPath)
      if (!isHere) return
      if (!data) setLost(t('failed'))
      const people = (data as unknown as Contact[] | undefined) ?? []
      const now = latest.current
      now.onChange(once(now.value.flatMap((one) => (one.address === waiting ? people : [one]))))
    }
    void add()
    return () => void (isHere = false)
  }, [waiting])
  const rest = value.slice(SHOWN)
  const change = (next: Entry[]) => {
    setLost('')
    onChange([...next.map(contactOf), ...rest])
  }
  const shown = (one: Contact): Entry => (groupOf(one) === '' ? entryOf(one) : { id: one.address, title: headline(one.name) || one.address, description: t('group.adding') })
  const hint = rest.length > 0 ? fill(t('people.further'), { count: count(t, rest.length) }) : undefined
  return <PeopleField variant="line" label={label} value={value.slice(0, SHOWN).map(shown)} hint={hint} found={found} error={error ?? (lost || undefined)} autoFocus={autoFocus} onSearch={(query) => void search(query)} onChange={change} />
}
