import type { BoundCommand, Shortcut } from './types'

export type KeyLike = { key: string; ctrlKey: boolean; metaKey: boolean; shiftKey: boolean; altKey: boolean }

const SYMBOLS: Readonly<Record<string, string>> = {
  arrowleft: '←',
  arrowright: '→',
  arrowup: '↑',
  arrowdown: '↓',
  enter: 'Enter',
  escape: 'Esc',
  delete: 'Del',
  backspace: '⌫',
  ' ': 'Space',
  '[': '[',
  ']': ']',
}

function keyLabel(key: string): string {
  return SYMBOLS[key.toLowerCase()] ?? (key.length === 1 ? key.toUpperCase() : key)
}

export type ShortcutStyle = { apple: boolean; ctrl: string; shift: string }

export function formatShortcut(shortcut: Shortcut, style: ShortcutStyle): string {
  const key = keyLabel(shortcut.key)
  if (style.apple) return `${shortcut.alt ? '⌥' : ''}${shortcut.shift ? '⇧' : ''}${shortcut.mod ? '⌘' : ''}${key}`
  return [shortcut.mod ? style.ctrl : null, shortcut.alt ? 'Alt' : null, shortcut.shift ? style.shift : null, key].filter(Boolean).join('+')
}

export function matchesShortcut(event: KeyLike, shortcut: Shortcut): boolean {
  const mod = event.ctrlKey || event.metaKey
  if (Boolean(shortcut.mod) !== mod) return false
  if (Boolean(shortcut.alt) !== event.altKey) return false
  if (Boolean(shortcut.shift) !== event.shiftKey) return false
  return event.key.toLowerCase() === shortcut.key.toLowerCase()
}

export function findByShortcut(commands: Iterable<BoundCommand>, event: KeyLike): BoundCommand | null {
  for (const command of commands) {
    const all = command.shortcut ? [command.shortcut, ...command.alsoWith] : command.alsoWith
    if (all.some((shortcut) => matchesShortcut(event, shortcut))) return command
  }
  return null
}
