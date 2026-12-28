import { RichText, useCall, useRef, useState, type Doc as RichDoc } from '@a-cloud/ui'
import { get } from './generated.ts'
import type { Doc, Person } from './types.ts'

type Kind = 'mention' | 'issue'
type Hit = { id: number; label: string; text: string }
type Hits = { kind: Kind; query: string; hits: Hit[] }

const MOST_HITS = 8

function useHits(projectKey: string) {
  const call = useCall()
  const [found, setFound] = useState<Hits | undefined>(undefined)
  const people = async (query: string): Promise<Hit[]> => {
    const { data } = await call('get', get(`/${projectKey}/people?q=${encodeURIComponent(query)}` as `/${string}/people`))
    return ((data as Person[] | undefined) ?? []).map((person, index) => ({ id: index + 1, label: person.name, text: `@${person.name.replace(/\s+/g, '')}` }))
  }
  const issues = async (query: string): Promise<Hit[]> => {
    const { data } = await call('get', get(`/quick?q=${encodeURIComponent(query)}` as '/quick'))
    return ((data as { id: number; key: string; summary: string }[] | undefined) ?? []).map((issue) => ({ id: issue.id, label: `${issue.key} ${issue.summary}`.slice(0, 500), text: issue.key }))
  }
  const latest = useRef('')
  const search = async ({ kind, query }: { kind: Kind; query: string }) => {
    const asked = `${kind} ${query}`
    latest.current = asked
    const hits = await (kind === 'mention' ? people(query) : issues(query))
    if (latest.current === asked) setFound({ kind, query, hits: hits.slice(0, MOST_HITS) })
  }
  return { found, onSearch: (asked: { kind: Kind; query: string }) => void search(asked) }
}

type RichProps = { label: string; placeholder?: string; value: Doc | null; projectKey: string; autoFocus?: boolean; onSave?: (value: Doc | null) => Promise<boolean> | void; onChange?: (value: Doc | null) => void }

export function Rich({ label, placeholder, value, projectKey, autoFocus, onSave, onChange }: RichProps) {
  const hits = useHits(projectKey)
  const [unsaved, setUnsaved] = useState<{ doc: Doc | null } | null>(null)
  const shown = (unsaved === null ? value : unsaved.doc) as RichDoc | null
  const save = async (next: Doc | null) => setUnsaved((await onSave?.(next)) === false ? { doc: next } : null)
  if (onChange) return <RichText variant="field" label={label} placeholder={placeholder} value={shown} {...hits} onChange={(next) => onChange(next as Doc | null)} />
  if (!onSave) return <RichText label={label} value={shown} readOnly />
  return <RichText label={label} placeholder={placeholder} value={shown} autoFocus={autoFocus} {...hits} onSave={(next) => void save(next as Doc | null)} />
}
