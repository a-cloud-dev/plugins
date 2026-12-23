import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { frame } from './samples.ts'
import { MOST_SHIFTS, proposed } from './schedule.ts'
import type { Bar } from './types.ts'

const bar = (id: number, more: Partial<Bar> = {}): Bar => ({ id, key: `WEB-${id}`, projectId: 1, summary: `Issue ${id}`, startDate: null, dueDate: null, parentId: 9, sprintId: null, resolved: false, started: false, points: 2, ...more })
const epic = bar(9, { parentId: null })
const paces = [{ projectId: 1, pointsADay: 2, daysOff: { weekdays: [5, 6], dates: ['2027-01-06'] } }]
const asked = (children: Bar[], links: [number, number][] = [], everything = false, epics = [epic]) => ({
  roadmap: { epics, children, progress: [], links: links.map(([source, target]) => ({ source, target })), milestones: [] },
  paces,
  sprints: [{ id: 5, startsAt: 1_799_020_800, endsAt: 1_800_144_000 }],
  today: '2027-01-04',
  everything,
})
const spans = (...given: Parameters<typeof asked>) => Object.fromEntries(proposed(asked(...given)).shifts.map(({ id, start, end }) => [id, `${start.slice(5)} ${end.slice(5)}`]))

test('issues follow each other at the pace of the project, on working days', () => {
  expect(spans([bar(1), bar(2, { points: 4 }), bar(3)])).toEqual({ 1: '01-04 01-04', 2: '01-05 01-07', 3: '01-08 01-08', 9: '01-04 01-08' })
})

test('what blocks comes first, also over epics, and a circle ends', () => {
  expect(spans([bar(1), bar(2)], [[2, 1]])).toMatchObject({ 2: '01-04 01-04', 1: '01-05 01-05' })
  const other = bar(8, { parentId: null })
  expect(spans([bar(1), bar(2, { parentId: 8 })], [[8, 9]], false, [epic, other])).toMatchObject({ 2: '01-04 01-04', 1: '01-05 01-05' })
  expect(Object.keys(spans([bar(1), bar(2)], [[1, 2], [2, 1]]))).toEqual(expect.arrayContaining(['1', '2']))
})

test('dates that fit stay, late ones move with their length', () => {
  const fits = bar(1, { startDate: '2027-01-11', dueDate: '2027-01-12' })
  const late = bar(2, { startDate: '2026-12-14', dueDate: '2026-12-15' })
  const early = bar(3, { startDate: '2027-01-08', dueDate: '2027-01-08' })
  expect(spans([fits, late, early], [[1, 3]])).toEqual({ 2: '01-04 01-05', 3: '01-13 01-13', 9: '01-04 01-13' })
  expect(spans([fits], [], true)).toMatchObject({ 1: '01-04 01-04' })
})

test('what runs, is in a sprint or done is left alone', () => {
  const running = bar(1, { started: true, startDate: '2027-01-01', dueDate: '2027-01-08' })
  const inSprint = bar(2, { sprintId: 5 })
  expect(spans([running, inSprint, bar(3, { resolved: true })], [], true)).not.toHaveProperty('2')
  expect(Object.keys(spans([running], [], true))).toEqual(['9'])
})

test('a very long plan is suggested in parts and quickly', () => {
  const many = Array.from({ length: 1000 }, (_, n) => bar(n + 10))
  const began = performance.now()
  const { shifts, more } = proposed(asked(many, many.slice(1).map((entry): [number, number] => [entry.id - 1, entry.id])))
  expect([shifts.length, more]).toEqual([MOST_SHIFTS, 801])
  expect(performance.now() - began).toBeLessThan(2000)
})

test('suggested dates are tried first and saved only when applied', async () => {
  const plan = { projects: [1], roadmap: { epics: [epic], children: [bar(1)], progress: [], links: [], milestones: [] }, sprints: [], people: [], scenarios: [], teams: [], paces }
  const page = await openPage({ view: 'Plans', data: { frame, plan, asked: '', plans: [], panel: null }, visit: () => ({}) })
  await page.press(page.find('Button', 'Suggest dates'))
  expect(page.all('ListItem').map((item) => item.props.description)).toContain('2 points a day in the last sprints')
  await page.press(page.find('Button', 'Fill the gaps'))
  expect(page.visits.filter((visit) => visit.method !== 'get')).toEqual([])
  expect(page.find('Timeline', 'Plan').props.rows.every((row) => row.start !== undefined)).toBe(true)
  await page.press(page.find('Button', 'Apply'))
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/plan', data: { shifts: [{ id: 9 }, { id: 1 }] } })
  page.close()
})
