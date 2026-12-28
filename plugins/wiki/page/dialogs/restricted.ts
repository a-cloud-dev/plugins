import type { Party } from '../shared/types.ts'
import { keyOf } from './parties.ts'

export type Limit = 'none' | 'edit' | 'view'
export type Named = Party & { may: 'view' | 'edit' }
export type Restricted = { limit: Limit; named: Named[] }
type Held = { view: Party[]; edit: Party[] }

export function namedOf({ view, edit }: Held): Restricted {
  const editors = new Set(edit.map(keyOf))
  const viewers = view.filter((party) => !editors.has(keyOf(party)))
  const named: Named[] = [...edit.map((party) => ({ ...party, may: 'edit' as const })), ...viewers.map((party) => ({ ...party, may: edit.length === 0 ? ('edit' as const) : ('view' as const) }))]
  return { limit: view.length > 0 ? 'view' : edit.length > 0 ? 'edit' : 'none', named }
}

export function heldOf({ limit, named }: Restricted, me: Party): Held {
  if (limit === 'none') return { view: [], edit: [] }
  const all = [...named.filter((one) => keyOf(one) !== keyOf(me)).map(({ kind, id, name }) => ({ kind, id, name })), me]
  if (limit === 'edit') return { view: [], edit: all }
  const readers = new Set(named.filter((one) => one.may === 'view').map(keyOf))
  return { view: all, edit: readers.size === 0 ? [] : all.filter((one) => keyOf(one) === keyOf(me) || !readers.has(keyOf(one))) }
}
