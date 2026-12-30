import type { Entry } from '../core/given.ts'

export type Row = { entry: Entry; name: string; depth: number; isOpen: boolean }

const parentOf = (path: string): string => path.slice(0, Math.max(0, path.lastIndexOf('/')))
export const nameOf = (path: string): string => path.slice(path.lastIndexOf('/') + 1)
export const joinedPath = (folder: string, name: string): string => (folder ? `${folder}/${name}` : name)
export const folderOf = (entry: Entry | undefined): string => (entry ? (entry.kind === 'folder' ? entry.path : parentOf(entry.path)) : '')

export function rowsOf(entries: readonly Entry[], closed: ReadonlySet<string>): Row[] {
  const within = new Map<string, Entry[]>()
  for (const entry of entries) {
    const parent = parentOf(entry.path)
    within.set(parent, [...(within.get(parent) ?? []), entry])
  }
  const rows: Row[] = []
  const walk = (folder: string, depth: number): void => {
    const here = (within.get(folder) ?? []).toSorted((one, other) => Number(other.kind === 'folder') - Number(one.kind === 'folder') || one.path.localeCompare(other.path, undefined, { numeric: true }))
    for (const entry of here) {
      const isOpen = entry.kind === 'folder' && !closed.has(entry.path)
      rows.push({ entry, name: nameOf(entry.path), depth, isOpen })
      if (isOpen) walk(entry.path, depth + 1)
    }
  }
  walk('', 0)
  return rows
}
