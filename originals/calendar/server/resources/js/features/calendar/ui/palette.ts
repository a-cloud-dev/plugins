import { LABEL_SIGNALS, SIGNAL_LIGHT, type Signal } from '@/ui/theme/signal'

export type CalendarColor = { signal: Signal; hex: string }

export const CALENDAR_COLORS: readonly CalendarColor[] = LABEL_SIGNALS.map((signal) => ({ signal, hex: SIGNAL_LIGHT[signal] }))

export const DEFAULT_COLOR = SIGNAL_LIGHT.blue

export const PERSON_SIGNALS: readonly Signal[] = ['blue', 'orange', 'green', 'violet', 'red', 'teal']

function rgb(hex: string): readonly [number, number, number] {
  const value = Number.parseInt(hex.slice(1), 16)
  return [(value >> 16) & 255, (value >> 8) & 255, value & 255]
}

const cache = new Map<string, Signal>()

export function signalFor(hex: string): Signal {
  const known = cache.get(hex)
  if (known) return known
  const [r, g, b] = rgb(/^#[0-9a-f]{6}$/i.test(hex) ? hex : DEFAULT_COLOR)
  let best: Signal = 'blue'
  let distance = Number.POSITIVE_INFINITY
  for (const { signal, hex: candidate } of CALENDAR_COLORS) {
    const [cr, cg, cb] = rgb(candidate)
    const gap = (r - cr) ** 2 + (g - cg) ** 2 + (b - cb) ** 2
    if (gap < distance) {
      distance = gap
      best = signal
    }
  }
  cache.set(hex, best)
  return best
}
