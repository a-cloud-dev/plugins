import { PeopleField, useEffect, useRef, useState, useT } from '@a-cloud/ui'
import { post, type PersonLine } from '../generated.ts'
import type { Act } from './act.ts'
import { statusText } from './status.ts'

export type Chosen = { id: string; name: string }
type Props = { label: string; chosen: Chosen[]; onChange: (people: Chosen[]) => void; act: Act; without?: string[]; autoFocus?: boolean; own?: boolean; line?: boolean }
type Entry = { id: string; title: string; description?: string; typed?: boolean; invalid?: boolean }
type Doubt = Entry & { why: 'asking' | 'nobody' | 'several' | 'failed' }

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

export function meant(name: string, found: readonly PersonLine[]): PersonLine | 'nobody' | 'several' {
  const [first, ...others] = found
  if (first === undefined) return 'nobody'
  if (others.length === 0) return first
  const [same, ...namesakes] = found.filter((one) => one.name.toLowerCase() === name.trim().toLowerCase())
  return same !== undefined && namesakes.length === 0 ? same : 'several'
}

export function PeoplePicker({ label, chosen, onChange, act, without = [], autoFocus, own = false, line = false }: Props) {
  const t = useT()
  const [asked, setAsked] = useState('')
  const [unknown, setUnknown] = useState<Doubt[]>([])
  const [found, setFound] = useState<{ query: string; people: Entry[] } | undefined>(undefined)
  const latest = useRef('')
  latest.current = asked
  const now = useRef(chosen)
  now.current = chosen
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
  const resolve = async (entry: Entry) => {
    const { value } = await act.ask<PersonLine[]>(post('/find-people'), { text: entry.title.trim(), own })
    const person = value === undefined ? 'failed' : meant(entry.title, value)
    if (typeof person === 'string') return setUnknown((before) => before.map((one) => (one.id === entry.id ? { ...one, why: person } : one)))
    setUnknown((before) => before.filter((one) => one.id !== entry.id))
    if (![...without, ...now.current.map((one) => one.id)].includes(person.id)) onChange([...now.current, { id: person.id, name: person.name }])
  }
  const isNobody = asked.trim() !== '' && found?.query === asked && found.people.length === 0
  const doubt = unknown.find((one) => one.why !== 'asking')
  const error = doubt === undefined ? (isNobody ? t('people.why.nobody') : undefined) : t(`people.why.${doubt.why}`).replace('{name}', doubt.title)
  return (
    <PeopleField
      label={label}
      variant={line ? 'line' : undefined}
      placeholder={t('people.type')}
      value={[...chosen.map(({ id, name }) => ({ id, title: name })), ...unknown.map(({ why: _why, ...entry }) => entry)]}
      found={offered}
      error={error}
      suggestedOnly
      autoFocus={autoFocus}
      onSearch={setAsked}
      onChange={(entries) => {
        const next = sorted(entries)
        const added = next.known.filter((one) => !chosen.some((before) => before.id === one.id))
        const isMeant = ({ title }: Entry) => added.some((one) => one.name.toLowerCase().includes(title.trim().toLowerCase()))
        const doubts = next.unknown.map((entry) => ({ ...entry, why: unknown.find((one) => one.id === entry.id)?.why ?? ('asking' as const) }))
        setUnknown(doubts.filter((one) => one.why !== 'several' || !isMeant(one)))
        onChange(next.known)
        now.current = next.known
        for (const entry of next.unknown) if (!unknown.some((one) => one.id === entry.id)) void resolve(entry)
      }}
    />
  )
}
