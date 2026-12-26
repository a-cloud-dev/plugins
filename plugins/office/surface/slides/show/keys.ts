import type { Step } from './run.ts'
import type { Pen } from './ink.tsx'

export type Command = { step: Step; value?: number } | { do: 'leave' | 'black' | 'white' | 'all' | 'clear' } | { pen: Pen['kind'] }

const FIXED: Readonly<Record<string, Command>> = {
  ArrowRight: { step: 'next' }, ArrowDown: { step: 'next' }, ' ': { step: 'next' }, PageDown: { step: 'next' }, Enter: { step: 'next' }, n: { step: 'next' },
  ArrowLeft: { step: 'back' }, ArrowUp: { step: 'back' }, PageUp: { step: 'back' }, Backspace: { step: 'back' }, p: { step: 'back' },
  Home: { step: 'to', value: 0 },
  Escape: { do: 'leave' }, '-': { do: 'all' }, g: { do: 'all' }, b: { do: 'black' }, '.': { do: 'black' }, w: { do: 'white' }, ',': { do: 'white' }, e: { do: 'clear' },
}
const HELD: Readonly<Record<string, Command>> = { p: { pen: 'pen' }, i: { pen: 'highlighter' }, e: { pen: 'eraser' }, l: { pen: 'laser' }, a: { pen: 'arrow' } }

export class Typed {
  private digits = ''

  read({ key, held }: { key: string; held: boolean }, last: number): Command | null {
    if (held) return HELD[key.toLowerCase()] ?? null
    if (/^\d$/.test(key)) {
      this.digits += key
      return null
    }
    const digits = this.digits
    this.digits = ''
    if (key === 'Enter' && digits) return { step: 'to', value: Math.min(last, Math.max(0, Number(digits) - 1)) }
    if (key === 'End') return { step: 'to', value: last }
    return FIXED[key.length === 1 ? key.toLowerCase() : key] ?? null
  }
}
