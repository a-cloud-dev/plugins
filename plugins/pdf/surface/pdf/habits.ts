import { useState } from 'react'
import { useWords } from '../core/words.ts'
import { useFrame, useHost, type Host } from './host.ts'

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

export const MOST_SETS = 20
type NamedSet = { name: string; how: unknown }
export type Sets = { sets: readonly NamedSet[]; chosen: string; take: (name: string) => void; save: (name: string) => void; remove: (name: string) => void }

export function setsOf(kept: string | undefined): NamedSet[] {
  try {
    const held = JSON.parse(kept ?? '[]') as unknown
    if (!Array.isArray(held)) return []
    return held.filter((part): part is NamedSet => typeof (part as NamedSet | null)?.name === 'string' && 'how' in (part as object))
  } catch {
    return []
  }
}

export const withSet = (sets: readonly NamedSet[], name: string, how: unknown): NamedSet[] =>
  [...sets.filter((held) => held.name !== name), { name, how }].sort((one, two) => one.name.localeCompare(two.name))

const HEADER = { texts: ['', '', '', '', '<<1>>', ''], size: 9, color: '#1d2433', face: 'sans', upright: 36, side: 72, shrink: false }
const WATERMARK = { text: '', size: 72, opacity: 25, turned: 45, color: '#d92d20', behind: false, share: 50, right: 0, up: 0 }

export function keepHabit({ frame, surface }: Pick<Host, 'frame' | 'surface'>, kind: string, settings: string): void {
  frame.set({ habits: { ...frame.get().habits, [kind]: settings } })
  surface.send('habit', { kind, settings })
}

function useHabit<Of extends object>(kind: Kind, first: Of) {
  const host = useHost()
  const [how, setHow] = useState(() => habitOf(host.frame.get().habits[kind], first))
  const change = (part: Partial<Of>) => setHow((held) => ({ ...held, ...part }))
  const keep = () => keepHabit(host, kind, JSON.stringify(how))
  const held = useFrame(({ habits }) => habits[`${kind}Sets`])
  const known = setsOf(held)
  const whole = (set: NamedSet) => habitOf(JSON.stringify(set.how), first)
  const put = (next: readonly NamedSet[]) => keepHabit(host, `${kind}Sets`, JSON.stringify(next))
  const sets: Sets = {
    sets: known,
    chosen: known.find((set) => JSON.stringify(whole(set)) === JSON.stringify(how))?.name ?? '',
    take: (name) => known.filter((set) => set.name === name).forEach((set) => setHow(whole(set))),
    save: (name) => put(withSet(known, name, how)),
    remove: (name) => put(known.filter((set) => set.name !== name)),
  }
  return { how, change, keep, sets }
}

export const useHeaderHabit = () => useHabit('header', HEADER)

export function useWatermarkHabit() {
  const say = useWords()
  return useHabit('watermark', { ...WATERMARK, text: say(['DRAFT', 'ENTWURF']) })
}
