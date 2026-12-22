import type { ContactSummary } from '@/types/api'

export type Selection = ReadonlyMap<string, ContactSummary>

export const NONE: Selection = new Map()

export function toggle(selection: Selection, contact: ContactSummary): Selection {
  const next = new Map(selection)
  if (next.has(contact.id)) next.delete(contact.id)
  else next.set(contact.id, contact)
  return next
}

export function addMany(selection: Selection, contacts: readonly ContactSummary[]): Selection {
  const next = new Map(selection)
  for (const contact of contacts) next.set(contact.id, contact)
  return next
}

export function dropMany(selection: Selection, ids: ReadonlySet<string>): Selection {
  return new Map([...selection].filter(([id]) => !ids.has(id)))
}

export function labelState(selection: Selection, label: string): boolean | 'mixed' {
  const contacts = [...selection.values()]
  const having = contacts.filter((contact) => contact.labels.includes(label)).length
  if (having === 0) return false
  return having === contacts.length ? true : 'mixed'
}
