import { useState } from 'react'
import { useWords } from '../core/words.ts'
import { useHost } from './host.ts'

export type Kind = 'header' | 'watermark'
export type Habits = Readonly<Record<string, string>>

const alike = (first: unknown, held: unknown): boolean => {
  if (!Array.isArray(first)) return typeof held === typeof first && (typeof held !== 'number' || Number.isFinite(held))
  return Array.isArray(held) && held.length === first.length && first.every((part, at) => alike(part, held[at]))
}

export function habitOf<Of extends object>(kept: string | undefined, first: Of): Of {
  try {
    const held = JSON.parse(kept ?? '{}') as Partial<Of> | null
    const known = Object.entries(first).map(([name, value]) => [name, alike(value, held?.[name as keyof Of]) ? held?.[name as keyof Of] : value])
    return Object.fromEntries(known) as Of
  } catch {
    return first
  }
}

const HEADER = { texts: ['', '', '', '', '<<1>>', ''], size: 9, color: '#1d2433', face: 'sans', upright: 36, side: 72, shrink: false }
const WATERMARK = { text: '', size: 72, opacity: 25, turned: 45, color: '#d92d20', behind: false, share: 50, right: 0, up: 0 }

function useHabit<Of extends object>(kind: Kind, first: Of) {
  const { frame, surface } = useHost()
  const [how, setHow] = useState(() => habitOf(frame.get().habits[kind], first))
  const change = (part: Partial<Of>) => setHow((held) => ({ ...held, ...part }))
  const keep = () => {
    const settings = JSON.stringify(how)
    frame.set({ habits: { ...frame.get().habits, [kind]: settings } })
    surface.send('habit', { kind, settings })
  }
  return { how, change, keep }
}

export const useHeaderHabit = () => useHabit('header', HEADER)

export function useWatermarkHabit() {
  const say = useWords()
  return useHabit('watermark', { ...WATERMARK, text: say(['DRAFT', 'ENTWURF']) })
}
