import type { ReactNode } from 'react'
import { Menu, type MenuEntry } from '@/ui/Menu'
import type { PersonRef } from './intents'
import { useConnect, usePageProps } from './useConnect'

type Props = { person: PersonRef; known?: boolean; children?: ReactNode; extra?: readonly MenuEntry[] }

export function PersonMenu({ person, known, children, extra = [] }: Props) {
  const connect = useConnect()
  const props = usePageProps()
  const label = children ?? <span className="truncate">{person.name}</span>
  if (person.username && person.username === props?.me?.username) return <>{label}</>
  const entries = [{ kind: 'heading' as const, id: 'who', label: person.email ? `${person.name} · ${person.email}` : person.name }, ...connect.person(person, known), ...extra]
  return (
    <Menu
      entries={entries}
      trigger={
        <span role="button" tabIndex={0} className="inline-flex min-w-0 cursor-pointer items-center gap-2 rounded-sm outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring/40">
          {label}
        </span>
      }
    />
  )
}
