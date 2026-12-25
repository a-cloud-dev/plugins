import { PeopleField, type Person, useRef, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'

export type Party = { kind: 'user' | 'group'; id: string; name: string }

const idOf = (party: Party): string => `${party.kind}:${party.id}`

export function PeoplePicker({ act, without, onPick }: { act: Act; without: string[]; onPick: (party: Party) => void }) {
  const t = useT()
  const [found, setFound] = useState<{ query: string; parties: Party[] }>({ query: '', parties: [] })
  const [typed, setTyped] = useState<Person[]>([])
  const asked = useRef('')
  const search = async (query: string) => {
    asked.current = query
    const parties = query.trim() === '' ? [] : await act.ask<Party[]>(`/parties?q=${encodeURIComponent(query)}`, [])
    if (asked.current === query) setFound({ query, parties: parties.filter((party) => !without.includes(idOf(party))) })
  }
  const change = (chosen: Person[]) => {
    const party = found.parties.find((one) => chosen.some((person) => person.id === idOf(one)))
    setTyped(party ? [] : chosen)
    if (party) onPick(party)
  }
  const people = found.parties.map((party) => ({ id: idOf(party), title: party.name, description: t(`party.${party.kind}`) }))
  return (
    <PeopleField
      autoFocus
      suggestedOnly
      label={t('share.find')}
      value={typed}
      found={{ query: found.query, people }}
      hint={found.query.trim() !== '' && people.length === 0 ? t('share.nobody') : undefined}
      onSearch={(query) => void search(query)}
      onChange={change}
    />
  )
}
