import type { BoundCommand } from '../commands/types'
import type { MenuNode, MenuSpec } from './types'

export function pruneEntries(entries: readonly MenuNode[], commands: ReadonlyMap<string, BoundCommand>): MenuNode[] {
  const kept: MenuNode[] = []
  for (const entry of entries) {
    if (entry.kind === 'command') {
      if (commands.get(entry.id)?.visible) kept.push(entry)
    } else if (entry.kind === 'custom') {
      if (commands.get(entry.id)?.visible) kept.push(entry)
    } else if (entry.kind === 'submenu') {
      const inner = pruneEntries(entry.entries, commands)
      if (inner.length > 0) kept.push({ ...entry, entries: inner })
    } else if (kept.length > 0 && kept[kept.length - 1]?.kind !== 'separator') {
      kept.push(entry)
    }
  }
  const last = kept[kept.length - 1]
  return last && last.kind === 'separator' ? kept.slice(0, -1) : kept
}

export function pruneMenus(menus: readonly MenuSpec[], commands: ReadonlyMap<string, BoundCommand>): MenuSpec[] {
  return menus.flatMap((menu) => {
    const entries = pruneEntries(menu.entries, commands)
    return entries.length > 0 ? [{ ...menu, entries }] : []
  })
}
