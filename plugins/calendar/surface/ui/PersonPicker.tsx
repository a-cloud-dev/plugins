import { Suspense, useState } from 'react'
import { Avatar } from './Avatar'
import { IconButton } from './Button'
import { InlineInput } from './kit/InlineInput'
import { FIRST_MATCH, matchKeys } from './matchKeys'
import { cn } from './shadcn/utils'
import { XIcon } from 'lucide-react'

export type PickedPerson = { id: string; name: string; email: string }
export type PersonMatch = { id: string; address: string; name: string }

type Props = {
  chosen: readonly PickedPerson[]
  onChange: (people: PickedPerson[]) => void
  useMatches: (query: string) => readonly PersonMatch[]
  label: string
  placeholder: string
  removeLabel: (name: string) => string
  exclude?: readonly string[]
}

function Matches({ query, taken, useMatches, onPick }: { query: string; taken: ReadonlySet<string>; useMatches: Props['useMatches']; onPick: (person: PickedPerson) => void }) {
  const matches = useMatches(query).filter((person) => !taken.has(person.address.toLowerCase()))
  return (
    <ul className={cn('flex flex-col py-1', FIRST_MATCH)}>
      {matches.map((person) => (
        <li key={person.id}>
          <button
            type="button"
            data-match
            onClick={() => onPick({ id: person.id, name: person.name, email: person.address })}
            className="flex h-row w-full cursor-pointer items-center gap-2 rounded-md px-2 text-left text-sm outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring/40"
          >
            <Avatar name={person.name} size={24} />
            <span className="min-w-0 flex-1 truncate">{person.name}</span>
            {person.address === person.name ? null : <span className="truncate text-xs text-subtle">{person.address}</span>}
          </button>
        </li>
      ))}
    </ul>
  )
}

export function PersonPicker({ chosen, onChange, useMatches, label, placeholder, removeLabel, exclude = [] }: Props) {
  const [query, setQuery] = useState('')
  const needle = query.trim()
  const taken = new Set([...chosen.map((person) => person.email), ...exclude].map((email) => email.toLowerCase()))
  return (
    <div data-slot="person-picker" className="flex flex-col gap-1" {...matchKeys}>
      <div className="[&_input]:h-7">
        <InlineInput label={label} placeholder={placeholder} width="100%" value={query} onChange={(event) => setQuery(event.target.value)} />
      </div>
      {needle !== '' ? (
        <Suspense fallback={null}>
          <Matches
            query={needle}
            taken={taken}
            useMatches={useMatches}
            onPick={(person) => {
              onChange([...chosen, person])
              setQuery('')
            }}
          />
        </Suspense>
      ) : null}
      <ul className="flex flex-col">
        {chosen.map((person) => (
          <li key={person.email} className="group/person flex h-row items-center gap-2 rounded-md px-2 hover:bg-accent">
            <Avatar name={person.name} size={24} />
            <span className="min-w-0 flex-1 truncate text-sm">{person.name}</span>
            <span className="truncate text-xs text-subtle">{person.email}</span>
            <span className="md:opacity-0 md:group-focus-within/person:opacity-100 md:group-hover/person:opacity-100">
              <IconButton small icon={XIcon} label={removeLabel(person.name)} onClick={() => onChange(chosen.filter((other) => other.email !== person.email))} />
            </span>
          </li>
        ))}
      </ul>
    </div>
  )
}
