import { gridDays, hiddenWeekdays, isGridView, LIST_DAYS, stepAnchor, visibleRange, type ViewKind } from '@/state/range'
import { ymdOfDay } from '@/engine/time'
import type { CalendarEnv } from '@/state/env'

export const PHONE_VIEWS = ['day', '3days', 'week', 'month', 'agenda'] as const
export const PHONE_CHOICES = [...PHONE_VIEWS, 'year'] as const
export type PhoneView = (typeof PHONE_VIEWS)[number]
export type ShownView = ViewKind | '3days'

const PHONE_DAYS = 3

export type Place = { view: ShownView; day: number }

export type Range = { fromDay: number; toDay: number }

export function rangeOf(view: ShownView, anchor: number, weekStart: number, listDays = LIST_DAYS): Range {
  if (view === '3days') return { fromDay: anchor, toDay: anchor + PHONE_DAYS }
  if (view === 'year') return { fromDay: anchor, toDay: anchor + 1 }
  return visibleRange(view, anchor, weekStart, listDays)
}

export function stepOf(view: ShownView, anchor: number, direction: 1 | -1): number {
  return view === '3days' ? anchor + PHONE_DAYS * direction : stepAnchor(view, anchor, direction)
}

const KIT = {
  day: { view: 'day', days: 1 },
  '3days': { view: 'day', days: PHONE_DAYS },
  '4days': { view: 'day', days: 4 },
  week: { view: 'week' },
  workweek: { view: 'week' },
  month: { view: 'month' },
  year: { view: 'year' },
  agenda: { view: 'list' },
} as const

export function kitView(view: ShownView, weekStart: number, showWeekends: boolean, listDays = LIST_DAYS) {
  const hidden = view === '3days' ? [] : hiddenWeekdays(view, showWeekends)
  return { ...KIT[view], ...(view === 'agenda' ? { days: listDays } : {}), weekStart: view === 'workweek' ? 1 : weekStart, ...(hidden.length > 0 ? { hiddenWeekdays: [...hidden] } : {}) }
}

export function daysOf(view: ShownView, anchor: number, weekStart: number): number[] {
  if (view === '3days') return [anchor, anchor + 1, anchor + 2]
  return isGridView(view) ? gridDays(view, anchor, weekStart) : []
}

export function titleOf(view: ShownView, anchor: number, range: Range, isNarrow: boolean, { fmt }: Pick<CalendarEnv, 'fmt'>): string {
  if (view === 'year') return String(ymdOfDay(anchor).year)
  if (isNarrow) return fmt.monthLong(anchor)
  if (view === 'day') return fmt.dayLong(anchor)
  return view === 'month' || view === 'agenda' ? fmt.monthYear(anchor) : fmt.rangeTitle(range.fromDay, range.toDay - 1)
}
