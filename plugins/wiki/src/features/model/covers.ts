import type { Signal } from '@/ui/theme/signal'

export const COVERS = ['blue', 'green', 'yellow', 'red', 'purple', 'grey'] as const

const SIGNALS: Record<string, Signal> = { blue: 'blue', green: 'green', yellow: 'amber', red: 'red', purple: 'violet', grey: 'gray' }

const BACKGROUNDS: Record<Signal, string> = {
  blue: 'bg-signal-blue/25',
  green: 'bg-signal-green/25',
  amber: 'bg-signal-amber/25',
  red: 'bg-signal-red/25',
  violet: 'bg-signal-violet/25',
  gray: 'bg-signal-gray/25',
  indigo: 'bg-signal-indigo/25',
  orange: 'bg-signal-orange/25',
  teal: 'bg-signal-teal/25',
  pink: 'bg-signal-pink/25',
}

export function coverImage(name: string): string | null {
  const match = /^attachment:(\d+)$/.exec(name)
  return match ? `/wiki/attachments/${match[1]}` : null
}

export function coverClass(name: string): string | null {
  const signal = SIGNALS[name]
  return signal ? BACKGROUNDS[signal] : null
}
