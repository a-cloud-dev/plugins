import { useFound } from '@a-cloud/ui'
import { addressOf } from './filter.ts'
import { useAsk } from './act.ts'
import type { Party } from './types.ts'

type Asked = { kind: 'mention' | 'issue'; query: string }

const MOST = 20

export function useMentions() {
  const { ask } = useAsk()
  return useFound(async ({ kind, query }: Asked) => {
    const people = kind === 'mention' ? await ask<Party[]>(addressOf('/find/people', { q: query }), []) : []
    const hits = people.filter((party) => party.kind === 'user').map((party) => ({ id: Number(party.id), label: party.name, text: `@${party.name}` }))
    return { kind, query, hits: hits.slice(0, MOST) }
  })
}
