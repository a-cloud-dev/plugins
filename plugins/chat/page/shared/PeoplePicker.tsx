import { PeopleField, useEffect, useRef, useState, useT } from '@a-cloud/ui'
import { post, type PersonLine } from '../generated.ts'
import type { Act } from './act.ts'
import { statusText } from './status.ts'

export type Chosen = { id: string; name: string }
type Props = { label: string; chosen: Chosen[]; onChange: (people: Chosen[]) => void; act: Act; without?: string[]; autoFocus?: boolean; own?: boolean; line?: boolean }
type Entry = { id: string; title: string; description?: string; typed?: boolean; invalid?: boolean }

const WAIT_MS = 200
const MOST = 20

const entryOf = ({ id, name, status }: PersonLine): Entry => ({ id, title: name, ...(statusText(status) === '' ? {} : { description: statusText(status) }) })

export function sorted(entries: readonly { id: string; title: string; typed?: boolean | undefined; invalid?: boolean | undefined }[]): { known: Chosen[]; unknown: Entry[] } {
  const isUnknown = (entry: { typed?: boolean | undefined; invalid?: boolean | undefined }) => entry.typed === true || entry.invalid === true
  return {
    known: entries.filter((entry) => !isUnknown(entry)).map(({ id, title }) => ({ id, name: title })),
    unknown: entries.filter(isUnknown).map(({ id, title }) => ({ id, title, typed: true, invalid: true })),
  }
}

export function PeoplePicker({ label, chosen, onChange, act, without = [], autoFocus, own = false, line = false }: Props) {
  const t = useT()
  const [asked, setAsked] = useState('')
  const [unknown, setUnknown] = useState<Entry[]>([])
  const [found, setFound] = useState<{ query: string; people: Entry[] } | undefined>(undefined)
  const latest = useRef('')
  latest.current = asked
  useEffect(() => {
    if (asked.trim() === '') return
    const timer = setTimeout(() => {
      void act.ask<PersonLine[]>(post('/find-people'), { text: asked.trim(), own }).then(({ value }) => {
        if (asked === latest.current) setFound({ query: asked, people: (value ?? []).map(entryOf) })
      })
    }, WAIT_MS)
    return () => clearTimeout(timer)
  }, [asked])
  const taken = [...without, ...chosen.map((person) => person.id)]
  const offered = found && { query: found.query, people: found.people.filter((person) => !taken.includes(person.id)).slice(0, MOST) }
  const isNobody = asked.trim() !== '' && found?.query === asked && found.people.length === 0
  return (
    <PeopleField
      label={label}
      variant={line ? 'line' : undefined}
      placeholder={t('people.type')}
      value={[...chosen.map(({ id, name }) => ({ id, title: name })), ...unknown]}
      found={offered}
      error={isNobody || unknown.length > 0 ? t('people.nobody') : undefined}
      suggestedOnly
      autoFocus={autoFocus}
      onSearch={setAsked}
      onChange={(entries) => {
        const next = sorted(entries)
        setUnknown(next.unknown)
        onChange(next.known)
      }}
    />
  )
}
