import type { WorkSpan } from '@/host/api'
import type { WorkingHours } from '../engine/model'

export const spansOf = (work: readonly WorkSpan[], day: number): WorkSpan[] => work.filter((span) => span.day === day).sort((a, b) => a.start - b.start)

export const withDay = (work: readonly WorkSpan[], day: number, spans: readonly WorkSpan[]): WorkSpan[] => [...work.filter((span) => span.day !== day), ...spans].sort((a, b) => a.day - b.day || a.start - b.start)

export function isWorkable(work: readonly WorkSpan[]): boolean {
  return work.every((span) => span.start < span.end && work.every((other) => other === span || other.day !== span.day || other.end <= span.start || span.end <= other.start))
}

export function workingHoursOf(work: readonly WorkSpan[]): WorkingHours {
  return Object.fromEntries([...new Set(work.map(({ day }) => day))].map((day) => [day, spansOf(work, day).map(({ start, end }) => [start, end] as const)]))
}
