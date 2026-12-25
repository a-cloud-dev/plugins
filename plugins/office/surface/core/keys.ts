import { isApple } from './words.ts'

export type Pressed = Pick<KeyboardEvent, 'key' | 'code' | 'ctrlKey' | 'metaKey' | 'shiftKey' | 'altKey'>
export type Command = { id: string; label: string; location: string; shortcut: string | null; changes: boolean }
export type Found = { id: string; params: Record<string, unknown> }

const MODIFIERS = new Set(['Shift', 'Control', 'Alt', 'Meta', 'AltGraph', 'CapsLock', 'Dead'])
const MOVES = new Set(['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End', 'PageUp', 'PageDown'])
const NAMED: Record<string, string> = { ' ': 'Space', '+': 'Plus', _: '-' }
const ALIASES: Record<string, string> = { Left: 'ArrowLeft', Right: 'ArrowRight', Up: 'ArrowUp', Down: 'ArrowDown', Ctrl: 'Mod', Cmd: 'Mod', Esc: 'Escape', Del: 'Delete' }
const APPLE_MOVES: Record<string, string> = { ArrowLeft: 'Home', ArrowRight: 'End', ArrowUp: 'Mod+Home', ArrowDown: 'Mod+End' }

const ordered = (mod: boolean, alt: boolean, shift: boolean, key: string): string => `${mod ? 'Mod+' : ''}${alt ? 'Alt+' : ''}${shift ? 'Shift+' : ''}${key}`

export function chord(text: string): string {
  const parts = text
    .trim()
    .split('+')
    .map((part) => ALIASES[part] ?? part)
  const key = parts.at(-1) ?? ''
  const held = new Set(parts.slice(0, -1))
  return ordered(held.has('Mod'), held.has('Alt'), held.has('Shift'), key.length === 1 ? key.toUpperCase() : key)
}

const letterOf = ({ key, code }: Pressed): string => {
  if (key.length > 1) return key
  if (/^Digit\d$/.test(code)) return code.slice(5)
  return NAMED[key] ?? key.toUpperCase()
}

export class Keymap {
  private chords = new Map<string, string>()

  constructor(commands: readonly Command[]) {
    for (const { id, shortcut } of commands) {
      for (const text of shortcut?.split(' / ') ?? []) if (!this.chords.has(chord(text))) this.chords.set(chord(text), id)
    }
  }

  find(pressed: Pressed, apple = isApple()): Found | null {
    if (MODIFIERS.has(pressed.key)) return null
    const mod = apple ? pressed.metaKey : pressed.ctrlKey
    const move = apple && pressed.metaKey ? APPLE_MOVES[pressed.key] : undefined
    if (move) return this.exact(pressed.shiftKey ? move.replace(/(\w+)$/, 'Shift+$1') : move) ?? this.extended(move, pressed.shiftKey)
    const direct = this.exact(ordered(mod, pressed.altKey, pressed.shiftKey, letterOf(pressed))) ?? this.exact(ordered(mod, pressed.altKey, pressed.shiftKey, NAMED[pressed.key] ?? pressed.key.toUpperCase()))
    if (direct) return direct
    return MOVES.has(pressed.key) ? this.extended(ordered(mod, pressed.altKey, false, pressed.key), pressed.shiftKey) : null
  }

  private exact(text: string): Found | null {
    const id = this.chords.get(text)
    return id ? { id, params: {} } : null
  }

  private extended(text: string, extend: boolean): Found | null {
    const found = this.exact(text)
    return found && extend ? { ...found, params: { extend: true } } : found
  }
}
