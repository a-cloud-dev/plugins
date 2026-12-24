import type { Doc } from './types.ts'

const SILENT = new Set(['id'])

export function bare(doc: Doc | null): string {
  if (doc === null) return ''
  return JSON.stringify(doc, (name, value: unknown) => (SILENT.has(name) || value === null || value === false ? undefined : value))
}

function shared(one: string, other: string): number {
  const most = Math.min(one.length, other.length)
  let start = 0
  while (start < most && one[start] === other[start]) start += 1
  let end = 0
  while (end < most - start && one[one.length - 1 - end] === other[other.length - 1 - end]) end += 1
  return (start + end) / Math.max(one.length, other.length, 1)
}

export function isOverwriting(mine: Doc | null, known: Doc | null, theirs: Doc | null): boolean {
  const [own, before, now] = [bare(mine), bare(known), bare(theirs)]
  if (before === now || own === now) return false
  return shared(own, before) >= shared(own, now)
}

export function both(mine: Doc | null, theirs: Doc | null): Doc {
  return { type: 'doc', content: [...(theirs?.content ?? []), ...(mine?.content ?? [])] }
}
