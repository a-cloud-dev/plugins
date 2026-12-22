import { RRule, type Options, type Weekday as RRuleWeekday } from 'rrule'
import type { Frequency, RecurrenceRule, Weekday } from './model'
import { parseLocal } from './time'

const FREQUENCIES: Record<Frequency, number> = {
  yearly: RRule.YEARLY,
  monthly: RRule.MONTHLY,
  weekly: RRule.WEEKLY,
  daily: RRule.DAILY,
  hourly: RRule.HOURLY,
  minutely: RRule.MINUTELY,
  secondly: RRule.SECONDLY,
}

const WEEKDAY_OBJECTS: Record<Weekday, RRuleWeekday> = {
  mo: RRule.MO,
  tu: RRule.TU,
  we: RRule.WE,
  th: RRule.TH,
  fr: RRule.FR,
  sa: RRule.SA,
  su: RRule.SU,
}

function weekdayOf(day: Weekday, nth: number | undefined): RRuleWeekday {
  const base = WEEKDAY_OBJECTS[day]
  return nth === undefined ? base : base.nth(nth)
}

export function toRRuleOptions(rule: RecurrenceRule, startLocal: number): Partial<Options> {
  const options: Partial<Options> = {
    freq: FREQUENCIES[rule.frequency],
    interval: rule.interval ?? 1,
    dtstart: new Date(startLocal),
    tzid: null,
  }
  if (rule.firstDayOfWeek) options.wkst = WEEKDAY_OBJECTS[rule.firstDayOfWeek]
  if (rule.byDay?.length) options.byweekday = rule.byDay.map((entry) => weekdayOf(entry.day, entry.nthOfPeriod))
  if (rule.byMonthDay?.length) options.bymonthday = rule.byMonthDay
  if (rule.byMonth?.length) options.bymonth = rule.byMonth.map((month) => Number.parseInt(month, 10))
  if (rule.byYearDay?.length) options.byyearday = rule.byYearDay
  if (rule.byWeekNo?.length) options.byweekno = rule.byWeekNo
  if (rule.byHour?.length) options.byhour = rule.byHour
  if (rule.byMinute?.length) options.byminute = rule.byMinute
  if (rule.bySetPosition?.length) options.bysetpos = rule.bySetPosition
  if (rule.count !== undefined) options.count = rule.count
  if (rule.until !== undefined) options.until = new Date(parseLocal(rule.until))
  return options
}

export function buildRule(rule: RecurrenceRule, startLocal: number): RRule {
  return new RRule(toRRuleOptions(rule, startLocal))
}

export function startsBetween(rule: RRule, fromLocal: number, toLocal: number): number[] {
  return rule.between(new Date(fromLocal), new Date(toLocal), true).map((date) => date.getTime())
}

export function describeRule(rule: RecurrenceRule): string {
  return JSON.stringify(rule)
}
