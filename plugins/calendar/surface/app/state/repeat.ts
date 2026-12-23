import type { NDay, RecurrenceRule, Weekday } from '../engine/model'
import { dayOfIso, isoWeekday, ymdOfDay } from '../engine/time'

export type RepeatChoice = 'none' | 'daily' | 'weekdays' | 'weekly' | 'biweekly' | 'monthly' | 'yearly' | 'custom'
export type RepeatUnit = 'daily' | 'weekly' | 'monthly' | 'yearly'
export type RepeatEnd = { kind: 'never' } | { kind: 'on'; date: string } | { kind: 'after'; count: number }

export const REPEAT_CHOICES: readonly RepeatChoice[] = ['none', 'daily', 'weekdays', 'weekly', 'biweekly', 'monthly', 'yearly', 'custom']
export const REPEAT_UNITS: readonly RepeatUnit[] = ['daily', 'weekly', 'monthly', 'yearly']
export const WEEKDAYS: readonly Weekday[] = ['mo', 'tu', 'we', 'th', 'fr', 'sa', 'su']
export const MOST_REPEATS = 730
export const LONGEST_INTERVAL = 99

const PRESETS: Record<Exclude<RepeatChoice, 'none' | 'custom'>, RecurrenceRule> = {
  daily: { frequency: 'daily' },
  weekdays: { frequency: 'weekly', byDay: WEEKDAYS.slice(0, 5).map((day) => ({ day })) },
  weekly: { frequency: 'weekly' },
  biweekly: { frequency: 'weekly', interval: 2 },
  monthly: { frequency: 'monthly' },
  yearly: { frequency: 'yearly' },
}

export function weekdayOfDate(date: string): Weekday {
  return WEEKDAYS[isoWeekday(dayOfIso(date)) - 1] ?? 'mo'
}

function shapeOf(rule: RecurrenceRule, date: string): string {
  const { interval = 1, firstDayOfWeek: _first, byDay = [], ...rest } = rule
  const own = rule.frequency === 'weekly' && byDay.length === 1 && byDay[0]?.day === weekdayOfDate(date)
  const days = own ? [] : byDay.map(({ day, nthOfPeriod = 0 }) => `${nthOfPeriod}${day}`).sort()
  const filled = Object.entries(rest).filter(([, value]) => value !== undefined && !(Array.isArray(value) && value.length === 0))
  return JSON.stringify([interval, days, filled.sort(([a], [b]) => a.localeCompare(b))])
}

export function isSameRule(a: RecurrenceRule | undefined, b: RecurrenceRule | undefined, date: string): boolean {
  if (!a || !b) return a === b
  return shapeOf(a, date) === shapeOf(b, date)
}

export function choiceForRule(rule: RecurrenceRule, date: string): RepeatChoice {
  const found = Object.entries(PRESETS).find(([, preset]) => isSameRule(preset, rule, date))
  return (found?.[0] as RepeatChoice | undefined) ?? 'custom'
}

export function ruleForChoice(choice: RepeatChoice, date: string, current?: RecurrenceRule): RecurrenceRule | undefined {
  if (choice === 'none') return undefined
  if (choice !== 'custom') return PRESETS[choice]
  return current ?? { frequency: 'weekly', byDay: [{ day: weekdayOfDate(date) }] }
}

export function nthWeekdayOf(date: string): NDay {
  return { day: weekdayOfDate(date), nthOfPeriod: Math.ceil(ymdOfDay(dayOfIso(date)).day / 7) }
}

export function withUnit(rule: RecurrenceRule, unit: RepeatUnit, date: string): RecurrenceRule {
  const { interval, count, until } = rule
  return { frequency: unit, interval, count, until, ...(unit === 'weekly' ? { byDay: [{ day: weekdayOfDate(date) }] } : {}) }
}

export function withDay(rule: RecurrenceRule, day: Weekday, isOn: boolean): RecurrenceRule {
  const held = new Set(rule.byDay?.map((entry) => entry.day))
  const next = WEEKDAYS.filter((candidate) => (candidate === day ? isOn : held.has(candidate)))
  return next.length === 0 ? rule : { ...rule, byDay: next.map((entry) => ({ day: entry })) }
}

export function endOfRule(rule: RecurrenceRule): RepeatEnd {
  if (rule.count !== undefined) return { kind: 'after', count: rule.count }
  if (rule.until !== undefined) return { kind: 'on', date: rule.until.slice(0, 10) }
  return { kind: 'never' }
}

export function withEnd(rule: RecurrenceRule, end: RepeatEnd): RecurrenceRule {
  const { count: _count, until: _until, ...open } = rule
  if (end.kind === 'after') return { ...open, count: end.count }
  return end.kind === 'on' ? { ...open, until: `${end.date}T23:59:59` } : open
}
