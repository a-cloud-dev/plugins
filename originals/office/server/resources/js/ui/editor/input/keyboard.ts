import { NAVIGATION, normalizeShortcut } from '../engine/commands'
import type { EngineSession } from '../engine/session'

export type KeyLike = Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'metaKey' | 'shiftKey' | 'altKey'>

export type Resolved = { id: string; params: Record<string, unknown> }

const MODIFIERS = new Set(['Shift', 'Control', 'Alt', 'Meta', 'AltGraph', 'CapsLock', 'Dead'])

const APPLE_NAVIGATION: Record<string, string> = { ArrowLeft: 'Home', ArrowRight: 'End', ArrowUp: 'Mod+Home', ArrowDown: 'Mod+End' }

function appleShortcut(event: KeyLike): string | null {
  const target = APPLE_NAVIGATION[event.key]
  if (!target || !event.metaKey || event.ctrlKey || event.altKey) return null
  return target
}

export function resolveKey(session: Pick<EngineSession, 'commandForShortcut'>, event: KeyLike, apple: boolean): Resolved | null {
  if (MODIFIERS.has(event.key)) return null
  const mapped = apple ? appleShortcut(event) : null
  const shortcut = mapped ? (event.shiftKey ? `Shift+${mapped}` : mapped) : normalizeShortcut(event)
  const direct = session.commandForShortcut(shortcut)
  if (direct) return { id: direct, params: {} }
  if (!event.shiftKey) return null
  const plain = shortcut.replace('Shift+', '')
  if (!NAVIGATION.has(plain.split('+').pop() ?? '')) return null
  const extended = session.commandForShortcut(plain)
  return extended ? { id: extended, params: { extend: true } } : null
}

export function isPaletteKey(event: KeyLike): boolean {
  return (event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey && event.key.toLowerCase() === 'k'
}
