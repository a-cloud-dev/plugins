import { PeopleField, useState, type Person as Chosen } from '@a-cloud/ui'
import { useText } from './model.ts'
import type { Person } from './types.ts'

const MOST_FOUND = 20
const MOST_CHOSEN = 100

const plain = (text: string) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()

export function matching(people: readonly Person[], query: string, chosen: readonly string[]): Person[] {
  const words = plain(query).split(/\s+/).filter(Boolean)
  const once = [...new Map(people.map((person) => [person.id, person])).values()]
  const free = once.filter((person) => !chosen.includes(person.id))
  return free.filter((person) => words.every((word) => plain(person.name).includes(word))).slice(0, MOST_FOUND)
}

type PeopleChoiceProps = { label: string; people: readonly Person[]; value: readonly string[]; onChange: (people: string[]) => void }

export function PeopleChoice({ label, people, value, onChange }: PeopleChoiceProps) {
  const t = useText()
  const [query, setQuery] = useState<string | null>(null)
  const [unknown, setUnknown] = useState<Chosen[]>([])
  const titled = (id: string) => ({ id, title: people.find((person) => person.id === id)?.name || t('prj.deletedUser') })
  const found = query === null ? {} : { found: { query, people: matching(people, query, value).map(({ id }) => titled(id)) } }
  const change = (chosen: Chosen[]) => {
    setUnknown(chosen.filter((person) => person.typed).map((person) => ({ ...person, invalid: true })))
    onChange([...chosen.filter((person) => !person.typed).map((person) => person.id), ...value.slice(MOST_CHOSEN)])
  }
  return <PeopleField label={label} value={[...value.slice(0, MOST_CHOSEN).map(titled), ...unknown].slice(0, MOST_CHOSEN)} suggestedOnly {...found} onSearch={setQuery} onChange={change} />
}
