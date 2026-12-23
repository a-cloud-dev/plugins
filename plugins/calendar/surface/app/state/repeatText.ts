import type { Formatter } from '@/ui/schedule/format'
import { WEEKDAYS, type NDay, type RecurrenceRule } from '../engine/model'
import { dayOfIso, ymdOfDay } from '../engine/time'
import type { CalendarMessageKey, CalendarTranslator } from '../messages'
import { longDate } from './dates'
import { weekdayOfDate } from './repeat'

const MONDAY = 4
const WORKDAYS = 'mo,tu,we,th,fr'
const NTH: Record<string, CalendarMessageKey> = { '1': 'cal.rule.nth.1', '2': 'cal.rule.nth.2', '3': 'cal.rule.nth.3', '4': 'cal.rule.nth.4', '5': 'cal.rule.nth.5', '-1': 'cal.rule.nth.last' }

type Words = { t: CalendarTranslator; fmt: Formatter; locale: string }

const one = (n: number, single: CalendarMessageKey, many: CalendarMessageKey) => (n === 1 ? single : many)

export function nthText({ day, nthOfPeriod = 1 }: NDay, { t, fmt }: Omit<Words, 'locale'>): string {
  return t('cal.rule.nthDay', { nth: t(NTH[String(nthOfPeriod)] ?? 'cal.rule.nth.1'), day: fmt.weekdayLong(MONDAY + WEEKDAYS.indexOf(day)) })
}

function weekly(rule: RecurrenceRule, date: string, n: number, { t, fmt }: Words): string {
  const chosen = rule.byDay?.length ? rule.byDay.map((entry) => entry.day) : [weekdayOfDate(date)]
  const sorted = WEEKDAYS.filter((weekday) => chosen.includes(weekday))
  if (n === 1 && sorted.join(',') === WORKDAYS) return t('cal.repeat.weekdays')
  const name = (index: number) => (sorted.length > 2 ? fmt.weekdayShort(MONDAY + index) : fmt.weekdayLong(MONDAY + index))
  return t(one(n, 'cal.rule.week', 'cal.rule.weeks'), { n, days: sorted.map((weekday) => name(WEEKDAYS.indexOf(weekday))).join(', ') })
}

function monthly(rule: RecurrenceRule, date: string, n: number, words: Words): string {
  const entry = rule.byDay?.[0]
  if (entry) {
    const nth = { ...entry, nthOfPeriod: entry.nthOfPeriod ?? rule.bySetPosition?.[0] ?? 1 }
    return words.t(one(n, 'cal.rule.monthNth', 'cal.rule.monthsNth'), { n, day: nthText(nth, words) })
  }
  return words.t(one(n, 'cal.rule.month', 'cal.rule.months'), { n, day: (rule.byMonthDay ?? [ymdOfDay(dayOfIso(date)).day]).join(', ') })
}

function every(rule: RecurrenceRule, date: string, words: Words): string {
  const { t, locale } = words
  const n = rule.interval ?? 1
  if (rule.frequency === 'daily') return t(one(n, 'cal.repeat.daily', 'cal.rule.days'), { n })
  if (rule.frequency === 'weekly') return weekly(rule, date, n, words)
  if (rule.frequency === 'monthly') return monthly(rule, date, n, words)
  if (rule.frequency === 'yearly') return t(one(n, 'cal.rule.year', 'cal.rule.years'), { n, date: longDate(dayOfIso(date), locale, false) })
  return t('cal.recurring')
}

export function ruleText(rule: RecurrenceRule, date: string, words: Words): string {
  const text = every(rule, date, words)
  if (rule.count !== undefined) return words.t('cal.rule.count', { text, n: rule.count })
  return rule.until === undefined ? text : words.t('cal.rule.until', { text, date: longDate(dayOfIso(rule.until.slice(0, 10)), words.locale) })
}
