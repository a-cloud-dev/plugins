import { isoAt } from './clock.ts'

export type FreeLine = { person: string; known: boolean; taken: { start: string; end: string; maybe: boolean }[] }
export type Slot = { start: number; end: number }
export type Clash = { person: string; state: 'busy' | 'maybe' | 'unknown' }

const HALF_HOUR = 1_800_000
const FIRST_HOUR = 8
const LAST_HOUR = 18
const MOST_OFFERED = 3

const meets = (one: Slot, other: Slot): boolean => one.start < other.end && other.start < one.end

const without = (slot: Slot, own: Slot | null): Slot[] =>
  own === null || !meets(slot, own) ? [slot] : [{ start: slot.start, end: own.start }, { start: own.end, end: slot.end }].filter((left) => left.start < left.end)

const takenOf = (line: FreeLine, own: Slot | null) =>
  line.taken.flatMap((span) => without({ start: Date.parse(span.start), end: Date.parse(span.end) }, own).map((slot) => ({ ...slot, maybe: span.maybe })))

export const withMissing = (lines: readonly FreeLine[], people: readonly string[]): FreeLine[] => [
  ...lines,
  ...people.filter((person) => !lines.some((line) => line.person === person)).map((person) => ({ person, known: false, taken: [] })),
]

export function clashesOf(lines: readonly FreeLine[], slot: Slot, own: Slot | null = null): Clash[] {
  return lines.flatMap((line): Clash[] => {
    if (!line.known) return [{ person: line.person, state: 'unknown' }]
    const met = takenOf(line, own).filter((taken) => meets(taken, slot))
    if (met.length === 0) return []
    return [{ person: line.person, state: met.every((taken) => taken.maybe) ? 'maybe' : 'busy' }]
  })
}

export function offeredOf(lines: readonly FreeLine[], day: string, slot: Slot, own: Slot | null = null, now = Date.now()): number[] {
  const length = slot.end - slot.start
  const last = Date.parse(isoAt(day, LAST_HOUR, 0)) - length
  const found: number[] = []
  for (let start = Date.parse(isoAt(day, FIRST_HOUR, 0)); start <= last; start += HALF_HOUR) {
    const isFree = clashesOf(lines, { start, end: start + length }, own).every((clash) => clash.state === 'unknown')
    if (start > now && isFree) found.push(start)
  }
  const nearest = found.sort((one, other) => Math.abs(one - slot.start) - Math.abs(other - slot.start))
  return nearest.slice(0, MOST_OFFERED).sort((one, other) => one - other)
}
