import { expect, test } from 'vitest'
import { makeFormatter } from '@/ui/schedule/format'
import { makeEvent } from '../engine/build'
import type { RecurrenceRule } from '../engine/model'
import { calendarTranslator } from '../messages'
import { alignedPatch, monthlyDaysOf, withEnd } from './repeat'
import { ruleText } from './repeatText'

const TUESDAY = '2027-03-02'
const say = (rule: RecurrenceRule, locale: 'en' | 'de' = 'en') => ruleText(rule, TUESDAY, { t: calendarTranslator(locale), fmt: makeFormatter(locale, 'UTC'), locale })

test('a rule is put into words', () => {
  const rule: RecurrenceRule = { frequency: 'weekly', interval: 2, byDay: [{ day: 'th' }, { day: 'mo' }] }
  expect(say(withEnd(rule, { kind: 'on', date: '2027-06-03' }))).toBe('Every 2 weeks on Monday, Thursday, until June 3, 2027')
  expect(say(withEnd(rule, { kind: 'after', count: 5 }), 'de')).toBe('Alle 2 Wochen am Montag, Donnerstag, 5-mal')
  expect(say({ frequency: 'monthly', byDay: [{ day: 'fr', nthOfPeriod: -1 }] })).toBe('Every month on the last Friday')
  expect(say({ frequency: 'yearly' }, 'de')).toBe('Jedes Jahr am 2. März')
})

test('a day at the end of a month is also the last of its kind', () => {
  expect(monthlyDaysOf('2027-03-23')).toEqual([{ day: 'tu', nthOfPeriod: 4 }])
  expect(monthlyDaysOf('2027-04-27')).toEqual([{ day: 'tu', nthOfPeriod: 4 }, { day: 'tu', nthOfPeriod: -1 }])
  expect(monthlyDaysOf('2027-03-30')).toEqual([{ day: 'tu', nthOfPeriod: -1 }])
})

test('a series starts on the first day its new rule names', () => {
  const event = makeEvent('a', { start: '2027-03-02T09:00:00', recurrenceRules: [{ frequency: 'weekly' }] })
  const thursdays: RecurrenceRule = { frequency: 'weekly', byDay: [{ day: 'th' }] }
  expect(alignedPatch(event, '2027-03-16T09:00:00', {}, [thursdays], 'all').start).toBe('2027-03-18T09:00:00')
  expect(alignedPatch(event, '2027-03-16T09:00:00', {}, [{ frequency: 'daily' }], 'following').start).toBeUndefined()
})
