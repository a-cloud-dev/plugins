import { useRef, useState, type Doc } from '@a-cloud/ui'
import { useAsk } from './act.ts'
import type { Party } from './types.ts'

type Kind = 'mention' | 'issue'
type Found = { kind: Kind; query: string; hits: { id: number; label: string; text: string }[] }

export function useMentions(people: Record<string, number> = {}) {
  const { ask } = useAsk()
  const known = useRef(new Map(Object.entries(people)))
  const [found, setFound] = useState<Found>({ kind: 'mention', query: '', hits: [] })
  const search = async ({ kind, query }: { kind: Kind; query: string }) => {
    const people = kind === 'mention' ? await ask<Party[]>(`/find/people?q=${encodeURIComponent(query)}`, []) : []
    const hits = people.filter((party) => party.kind === 'user').map((party) => ({ id: Number(party.id), label: party.name, text: `@${party.name}` }))
    for (const hit of hits) known.current.set(hit.text, hit.id)
    setFound({ kind, query, hits: hits.slice(0, 20) })
  }
  return { found, known: known.current, onSearch: (asked: { kind: Kind; query: string }) => void search(asked) }
}

function named(node: Doc, known: Map<string, number>): Doc[] {
  const words = node.text ?? ''
  const hit = [...known.keys()].filter((name) => words.includes(name)).sort((one, other) => words.indexOf(one) - words.indexOf(other) || other.length - one.length)[0]
  if (hit === undefined) return words === '' ? [] : [node]
  const at = words.indexOf(hit)
  const mention = { type: 'mention', attrs: { userId: known.get(hit) ?? 0, label: hit.slice(1) } }
  return [...(at > 0 ? [{ ...node, text: words.slice(0, at) }] : []), mention, ...named({ ...node, text: words.slice(at + hit.length) }, known)]
}

export function withMentions(node: Doc, known: Map<string, number>): Doc {
  if (!node.content) return node
  return { ...node, content: node.content.flatMap((child) => (child.type === 'text' ? named(child, known) : [withMentions(child, known)])) }
}

export function withoutMentions(node: Doc, known: Map<string, number>): Doc {
  if (node.type === 'mention') {
    const name = `@${String(node.attrs?.label ?? '')}`
    known.set(name, Number(node.attrs?.userId))
    return { type: 'text', text: name }
  }
  return node.content ? { ...node, content: node.content.map((child) => withoutMentions(child, known)) } : node
}
