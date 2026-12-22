import type { CommandDescriptor } from './types'

export type MenuGroup = { name: string; commands: CommandDescriptor[] }

export type MenuTab = { name: string; groups: MenuGroup[] }

function sortGroups(entries: MenuGroup[], order: readonly string[] | undefined): MenuGroup[] {
  if (!order || order.length === 0) return entries
  const rank = (name: string) => {
    const index = order.indexOf(name)
    return index === -1 ? order.length : index
  }
  return [...entries].sort((a, b) => rank(a.name) - rank(b.name))
}

export function buildMenu(
  commands: readonly CommandDescriptor[],
  tabs: readonly string[],
  groupOrder?: Readonly<Record<string, readonly string[]>>,
): MenuTab[] {
  const byTab = new Map<string, Map<string, CommandDescriptor[]>>()
  for (const command of commands) {
    const [tab = '', group = ''] = command.location.split('›').map((part) => part.trim())
    if (!tabs.includes(tab)) continue
    const groups = byTab.get(tab) ?? new Map<string, CommandDescriptor[]>()
    const list = groups.get(group) ?? []
    list.push(command)
    groups.set(group, list)
    byTab.set(tab, groups)
  }
  return tabs.flatMap((name) => {
    const groups = byTab.get(name)
    if (!groups) return []
    const list = [...groups].map(([group, items]) => ({ name: group, commands: items }))
    return [{ name, groups: sortGroups(list, groupOrder?.[name]) }]
  })
}

const KEY_NAMES: Record<string, string> = { ArrowLeft: 'Left', ArrowRight: 'Right', ArrowUp: 'Up', ArrowDown: 'Down', ' ': 'Space' }

export const NAVIGATION = new Set(['Left', 'Right', 'Up', 'Down', 'Home', 'End', 'PageUp', 'PageDown'])

export function normalizeShortcut(event: Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'metaKey' | 'shiftKey' | 'altKey'>): string {
  const parts: string[] = []
  if (event.ctrlKey || event.metaKey) parts.push('Mod')
  if (event.altKey) parts.push('Alt')
  if (event.shiftKey) parts.push('Shift')
  const named = KEY_NAMES[event.key] ?? event.key
  parts.push(named.length === 1 ? named.toUpperCase() : named)
  return parts.join('+')
}

export function shortcutIndex(commands: readonly CommandDescriptor[]): Map<string, string> {
  const index = new Map<string, string>()
  for (const command of commands) {
    for (const key of command.shortcut.split(' / ')) {
      if (key) index.set(key.replace(/\+(.)$/, (_, last: string) => `+${last.toUpperCase()}`), command.id)
    }
  }
  return index
}

export function commandById(commands: readonly CommandDescriptor[], id: string): CommandDescriptor | undefined {
  return commands.find((command) => command.id === id)
}
