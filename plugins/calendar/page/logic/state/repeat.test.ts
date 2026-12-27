import { expect, test } from 'vitest'
import type { RecurrenceRule } from '../engine/model'
import { choiceForRule, endOfRule, isSameRule, nthWeekdayOf, ruleForChoice, withDay, withEnd, withUnit } from './repeat'

const WEDNESDAY = '2026-12-23'

test('a rule is shown as the choice it is, everything else as custom', () => {
  const rules: RecurrenceRule[] = [
    { frequency: 'daily', interval: 1 },
    { frequency: 'weekly', byDay: [{ day: 'we' }] },
    { frequency: 'weekly', byDay: [{ day: 'tu' }] },
    { frequency: 'weekly', interval: 2 },
    { frequency: 'daily', count: 5 },
    { frequency: 'daily', interval: 3 },
  ]
  expect(rules.map((rule) => choiceForRule(rule, WEDNESDAY))).toEqual(['daily', 'weekly', 'custom', 'biweekly', 'custom', 'custom'])
})

test('a custom rule starts from what was chosen before', () => {
  expect(ruleForChoice('custom', WEDNESDAY, { frequency: 'yearly' })).toEqual({ frequency: 'yearly' })
  expect(ruleForChoice('custom', WEDNESDAY)).toEqual({ frequency: 'weekly', byDay: [{ day: 'we' }] })
  expect(ruleForChoice('none', WEDNESDAY, { frequency: 'yearly' })).toBeUndefined()
})

test('one weekday always stays and the days stand in order', () => {
  const friday = withDay({ frequency: 'weekly', byDay: [{ day: 'fr' }] }, 'mo', true)
  expect(friday.byDay).toEqual([{ day: 'mo' }, { day: 'fr' }])
  const last: RecurrenceRule = { frequency: 'weekly', byDay: [{ day: 'fr' }] }
  expect(withDay(last, 'fr', false)).toBe(last)
})

test('an end replaces the other end and survives another unit', () => {
  const counted = withEnd({ frequency: 'daily', until: '2027-01-01T23:59:59' }, { kind: 'after', count: 4 })
  expect(counted).toEqual({ frequency: 'daily', count: 4 })
  expect(endOfRule(withUnit(counted, 'monthly', WEDNESDAY))).toEqual({ kind: 'after', count: 4 })
  expect(endOfRule(withEnd(counted, { kind: 'on', date: '2027-02-03' }))).toEqual({ kind: 'on', date: '2027-02-03' })
  expect(withEnd(counted, { kind: 'never' })).toEqual({ frequency: 'daily' })
})

test('the fourth Wednesday of a month', () => {
  expect(nthWeekdayOf(WEDNESDAY)).toEqual({ day: 'we', nthOfPeriod: 4 })
  expect(isSameRule(undefined, { frequency: 'daily' }, WEDNESDAY)).toBe(false)
})
