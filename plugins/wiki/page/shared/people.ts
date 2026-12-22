import { useState } from '@a-cloud/ui'
import { useAsk } from './act.ts'
import type { Party } from './types.ts'

type Found = { kind: 'mention' | 'issue'; query: string; hits: { id: number; label: string; text: string }[] }

export function useMentions() {
  const ask = useAsk()
  const [found, setFound] = useState<Found>({ kind: 'mention', query: '', hits: [] })
  const search = async ({ kind, query }: { kind: 'mention' | 'issue'; query: string }) => {
    const people = kind === 'mention' ? await ask<Party[]>(`/find/people?q=${encodeURIComponent(query)}`, []) : []
    const hits = people.filter((party) => party.kind === 'user').map((party) => ({ id: Number(party.id), label: party.name, text: `@${party.name}` }))
    setFound({ kind, query, hits: hits.slice(0, 20) })
  }
  return { found, onSearch: (asked: { kind: 'mention' | 'issue'; query: string }) => void search(asked) }
}
