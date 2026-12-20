import type { WikiNode } from '@/types/api'

export type Groups = ReadonlyMap<number | null, readonly WikiNode[]>

export function groupNodes(nodes: readonly WikiNode[]): Map<number | null, WikiNode[]> {
  const groups = new Map<number | null, WikiNode[]>()
  for (const node of nodes) {
    const list = groups.get(node.parentId) ?? []
    list.push(node)
    groups.set(node.parentId, list)
  }
  return groups
}

export function mergeGroups(loaded: Groups, fresh: Groups): Groups {
  return new Map([...loaded, ...fresh])
}

export function descendantOf(groups: Groups, candidate: number, ancestor: number): boolean {
  if (candidate === ancestor) return true
  return (groups.get(ancestor) ?? []).some((child) => descendantOf(groups, candidate, child.id))
}

export type Folds = { open: number[]; closed: number[] }

function ids(value: unknown): number[] {
  return Array.isArray(value) ? value.filter((entry): entry is number => typeof entry === 'number') : []
}

export function parseFolds(text: string): Folds {
  try {
    const raw: unknown = JSON.parse(text)
    if (typeof raw === 'object' && raw !== null && 'open' in raw && 'closed' in raw) return { open: ids(raw.open), closed: ids(raw.closed) }
  } catch {
    return { open: [], closed: [] }
  }
  return { open: [], closed: [] }
}

export function openFold(folds: Folds, id: number): Folds {
  return { open: [...folds.open.filter((entry) => entry !== id), id], closed: folds.closed.filter((entry) => entry !== id) }
}

export function closeFold(folds: Folds, id: number): Folds {
  return { open: folds.open.filter((entry) => entry !== id), closed: [...folds.closed.filter((entry) => entry !== id), id] }
}
