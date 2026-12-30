import { useFound, type Person as Chip } from '@a-cloud/ui'
import { addressOf } from '../shared/filter.ts'
import { useAsk } from '../shared/act.ts'
import type { Party } from '../shared/types.ts'

const MOST_FOUND = 20
const LONGEST = 500

type Who = { id: string; title: string; description?: string; group?: boolean }

export const keyOf = ({ kind, id }: { kind: string; id: string }): string => `${kind}:${id}`

export const partyOf = ({ id, title = '' }: { id: string; title?: string }): Party => {
  const at = id.indexOf(':')
  return { kind: id.slice(0, at), id: id.slice(at + 1), name: title }
}

export const whoOf = (party: Party): Who => ({ id: keyOf(party), title: party.name.slice(0, LONGEST) || '?', ...(party.kind === 'group' ? { group: true } : {}) })

export const chipOf = ({ id, title, group }: Who, groups = ''): Chip => ({ id, title, ...(group ? { description: groups } : {}) })

export function useParties<Shown>(shape: (who: Who) => Shown, { persons = false, without = [] }: { persons?: boolean; without?: string[] } = {}) {
  const { ask, failed } = useAsk()
  const { found, onSearch } = useFound(async (query: string) => {
    const hits = query.trim() === '' ? [] : await ask<Party[]>(addressOf('/find/people', { q: query }), [])
    const fitting = hits.filter((party) => !(persons && party.kind !== 'user') && !without.includes(keyOf(party)))
    return { query, people: fitting.slice(0, MOST_FOUND).map((party) => shape(whoOf(party))) }
  })
  return { ...(found ? { found } : {}), onSearch, failed }
}
