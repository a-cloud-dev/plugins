import { describe, expect, test } from 'vitest'
import fc from 'fast-check'
import { RRuleTemporal } from 'rrule-temporal'
import { makeEvent } from './build'
import { expandEvent } from './expand'
import type { Frequency, RecurrenceRule, Weekday } from './model'
import { formatLocal, MS_DAY, parseLocal, zoneTable } from './time'

const ctx = { displayZone: 'Europe/Berlin', myAddresses: ['me@a.cloud'] }
const RANGE = (from: string, to: string) => [parseLocal(`${from}T00:00:00`), parseLocal(`${to}T00:00:00`)] as const

function expand(event: ReturnType<typeof makeEvent>, from: string, to: string, zone = ctx.displayZone) {
  const [a, b] = RANGE(from, to)
  const table = zoneTable(zone)
  return expandEvent(event, table.localToInstant(a), table.localToInstant(b), { ...ctx, displayZone: zone })
}

describe('expansion basics', () => {
  test('single timed event keeps its instants', () => {
    const event = makeEvent('a', { start: '2026-12-15T13:00:00', timeZone: 'Europe/Berlin', duration: 'PT45M', title: 'Mittag' })
    const [only] = expand(event, '2026-12-14', '2026-12-21')
    expect(only?.endMs).toBe((only?.startMs ?? 0) + 45 * 60_000)
    expect(only?.startMs).toBe(Date.UTC(2026, 11, 15, 12, 0))
  })

  test('floating events follow the display zone', () => {
    const event = makeEvent('f', { start: '2026-12-15T09:00:00', timeZone: null })
    const berlin = expand(event, '2026-12-14', '2026-12-21', 'Europe/Berlin')[0]
    const newYork = expand(event, '2026-12-14', '2026-12-21', 'America/New_York')[0]
    expect(berlin?.startMs).toBe(Date.UTC(2026, 11, 15, 8))
    expect(newYork?.startMs).toBe(Date.UTC(2026, 11, 15, 14))
  })

  test('all-day events are date based', () => {
    const event = makeEvent('d', { start: '2026-12-24T00:00:00', showWithoutTime: true, duration: 'P3D' })
    const [only] = expand(event, '2026-12-14', '2026-12-31')
    expect(only?.endDay).toBe((only?.startDay ?? 0) + 3)
  })

  test('weekly series with an exception, an override and a moved occurrence', () => {
    const event = makeEvent('s', {
      start: '2026-12-01T10:00:00',
      timeZone: 'Europe/Berlin',
      duration: 'PT30M',
      title: 'Standup',
      recurrenceRules: [{ frequency: 'weekly', byDay: [{ day: 'tu' }] }],
      recurrenceOverrides: {
        '2026-12-08T10:00:00': { excluded: true },
        '2026-12-15T10:00:00': { start: '2026-12-16T11:00:00', title: 'Standup (verschoben)' },
      },
    })
    const found = expand(event, '2026-12-01', '2027-01-01')
    const titles = found.map((o) => `${formatLocal(zoneTable('Europe/Berlin').instantToLocal(o.startMs))} ${o.title}`)
    expect(titles).toEqual([
      '2026-12-01T10:00:00 Standup',
      '2026-12-16T11:00:00 Standup (verschoben)',
      '2026-12-22T10:00:00 Standup',
      '2026-12-29T10:00:00 Standup',
    ])
  })

  test('an occurrence moved into the range from outside is found', () => {
    const event = makeEvent('m', {
      start: '2026-01-05T10:00:00',
      timeZone: 'Europe/Berlin',
      recurrenceRules: [{ frequency: 'weekly' }],
      recurrenceOverrides: { '2026-01-12T10:00:00': { start: '2026-06-02T15:00:00' } },
    })
    expect(expand(event, '2026-05-30', '2026-06-04').map((o) => o.recurrenceId)).toEqual(['2026-06-01T10:00:00', '2026-01-12T10:00:00'])
  })

  test('daily 02:30 across the spring change lands after the gap', () => {
    const event = makeEvent('g', {
      start: '2026-03-28T02:30:00',
      timeZone: 'Europe/Berlin',
      duration: 'PT1H',
      recurrenceRules: [{ frequency: 'daily', count: 3 }],
    })
    const table = zoneTable('Europe/Berlin')
    const locals = expand(event, '2026-03-27', '2026-04-02').map((o) => formatLocal(table.instantToLocal(o.startMs)))
    expect(locals).toEqual(['2026-03-28T02:30:00', '2026-03-29T03:30:00', '2026-03-30T02:30:00'])
  })

  test('excluded rules remove matching starts', () => {
    const event = makeEvent('x', {
      start: '2026-12-01T09:00:00',
      timeZone: 'UTC',
      recurrenceRules: [{ frequency: 'daily', count: 10 }],
      excludedRecurrenceRules: [{ frequency: 'weekly', byDay: [{ day: 'sa' }, { day: 'su' }] }],
    })
    expect(expand(event, '2026-12-01', '2026-12-31', 'UTC')).toHaveLength(8)
  })
})

const FREQ_TEXT: Record<Frequency, string> = {
  yearly: 'YEARLY', monthly: 'MONTHLY', weekly: 'WEEKLY', daily: 'DAILY', hourly: 'HOURLY', minutely: 'MINUTELY', secondly: 'SECONDLY',
}

function toRfc(rule: RecurrenceRule): string {
  const parts = [`FREQ=${FREQ_TEXT[rule.frequency]}`, `INTERVAL=${rule.interval ?? 1}`]
  if (rule.count) parts.push(`COUNT=${rule.count}`)
  if (rule.byDay?.length) parts.push(`BYDAY=${rule.byDay.map((d) => `${d.nthOfPeriod ?? ''}${d.day.toUpperCase()}`).join(',')}`)
  if (rule.byMonthDay?.length) parts.push(`BYMONTHDAY=${rule.byMonthDay.join(',')}`)
  return parts.join(';')
}

const zones = ['UTC', 'Europe/Berlin', 'America/New_York', 'Asia/Kolkata', 'Australia/Sydney', 'America/Sao_Paulo']
const weekdays: Weekday[] = ['mo', 'tu', 'we', 'th', 'fr', 'sa', 'su']

const ruleArb: fc.Arbitrary<RecurrenceRule> = fc.oneof(
  fc.record({ frequency: fc.constant<Frequency>('daily'), interval: fc.integer({ min: 1, max: 5 }), count: fc.integer({ min: 1, max: 60 }) }),
  fc.record({
    frequency: fc.constant<Frequency>('weekly'),
    interval: fc.integer({ min: 1, max: 4 }),
    count: fc.integer({ min: 1, max: 40 }),
    byDay: fc.uniqueArray(fc.constantFrom(...weekdays), { minLength: 1, maxLength: 3 }).map((days) => days.map((day) => ({ day }))),
  }),
  fc.record({
    frequency: fc.constant<Frequency>('monthly'),
    interval: fc.integer({ min: 1, max: 3 }),
    count: fc.integer({ min: 1, max: 24 }),
    byMonthDay: fc.array(fc.integer({ min: 1, max: 28 }), { minLength: 1, maxLength: 2 }),
  }),
  fc.record({
    frequency: fc.constant<Frequency>('monthly'),
    count: fc.integer({ min: 1, max: 24 }),
    byDay: fc.record({ day: fc.constantFrom(...weekdays), nthOfPeriod: fc.constantFrom(1, 2, 3, -1) }).map((entry) => [entry]),
  }),
)

describe('agreement with the reference library rrule-temporal (outside 02:00 gaps, where it skips instead of shifting forward)', () => {
  test('same instants for random rules in random zones with DST', () => {
    fc.assert(
      fc.property(
        ruleArb,
        fc.constantFrom(...zones),
        fc.integer({ min: Date.UTC(2025, 0, 1) / MS_DAY, max: Date.UTC(2027, 11, 1) / MS_DAY }),
        fc.integer({ min: 0, max: 47 }),
        (rule, zone, startDay, halfHour) => {
          const outsideGap = halfHour >= 4 && halfHour <= 5 ? halfHour + 8 : halfHour
          const startLocal = startDay * MS_DAY + outsideGap * 30 * 60_000
          const event = makeEvent('p', { start: formatLocal(startLocal), timeZone: zone, duration: 'PT1H', recurrenceRules: [rule] })
          const table = zoneTable(zone)
          const from = table.localToInstant(startLocal) - MS_DAY
          const to = from + 800 * MS_DAY
          const mine = expandEvent(event, from, to, { displayZone: zone, myAddresses: [''] }).map((o) => o.startMs).sort((a, b) => a - b)
          const stamp = formatLocal(startLocal).replace(/[-:]/g, '')
          const reference = new RRuleTemporal({ rruleString: `DTSTART;TZID=${zone}:${stamp}\nRRULE:${toRfc(rule)}` })
          const theirs = reference
            .between(new Date(from), new Date(to - 1), true)
            .map((z) => z.epochMilliseconds)
            .sort((a, b) => a - b)
          expect(mine).toEqual(theirs)
        },
      ),
      { numRuns: 150 },
    )
  })
})
