import { SearchQuery } from '@codemirror/search'
import { ChangeSet } from '@codemirror/state'
import type { Workspace } from '../core/workspace.ts'

export type Hit = { id: string; path: string; line: number; before: string; words: string; after: string }
export type Wanted = { search: string; caseSensitive: boolean; regexp: boolean; wholeWord: boolean }

export const MOST_HITS = 500
const BEFORE = 12
const AROUND = 60

const queryOf = (wanted: Wanted, replace = ''): SearchQuery => new SearchQuery({ ...wanted, replace, literal: !wanted.regexp })

export const isUsable = (wanted: Wanted): boolean => wanted.search !== '' && queryOf(wanted).valid

export function hitsIn(work: Workspace, wanted: Wanted): Hit[] {
  if (!isUsable(wanted)) return []
  const hits: Hit[] = []
  for (const { id, path, kind } of work.seen.get().entries) {
    const doc = kind === 'text' ? work.text(id) : undefined
    if (!doc) continue
    const cursor = queryOf(wanted).getCursor(doc)
    for (let next = cursor.next(); !next.done; next = cursor.next()) {
      const { from, to } = next.value
      const line = doc.lineAt(from)
      const end = Math.min(to, line.to)
      hits.push({ id, path, line: line.number, before: doc.sliceString(Math.max(line.from, from - BEFORE), from), words: doc.sliceString(from, end), after: doc.sliceString(end, Math.min(line.to, end + AROUND)) })
      if (hits.length >= MOST_HITS) return hits
    }
  }
  return hits
}

export function replaceAll(work: Workspace, wanted: Wanted, replace: string): number {
  if (!isUsable(wanted)) return 0
  let count = 0
  for (const { id, kind } of work.seen.get().entries) {
    const doc = kind === 'text' ? work.written(id)?.doc : undefined
    if (!doc) continue
    const changes: { from: number; to: number; insert: string }[] = []
    const cursor = queryOf(wanted).getCursor(doc)
    for (let next = cursor.next(); !next.done; next = cursor.next()) {
      const { from, to } = next.value
      const insert = wanted.regexp ? doc.sliceString(from, to).replace(new RegExp(wanted.search, wanted.caseSensitive ? 'mu' : 'imu'), replace) : replace
      if (to > from) changes.push({ from, to, insert })
    }
    count += changes.length
    if (changes.length > 0) work.type(id, ChangeSet.of(changes, doc.length))
  }
  return count
}
