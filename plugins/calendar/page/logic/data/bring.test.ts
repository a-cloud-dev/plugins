import { expect, test, vi } from 'vitest'
import { bring, type Bringing } from './bring'
import type { Ask } from './patient'

const why = { broken: 0, nameless: 0, large: 0, full: 0, hidden: 0, other: 0 }
const zones = [[10, 20]]
const parts = [[[20, 30]], [[30, 40], [60, 70]], [[40, 60]]]
const plan = { isCalendar: true, done: { added: 0, updated: 0, skipped: 2, why: { ...why, large: 2 } }, zones, parts }
const taken = { added: 10, updated: 0, skipped: 1, why: { ...why, broken: 1 } }
const answer: Ask = async (path) => (path.endsWith('/plan') ? plan : taken)
const how = (ask: Ask, more: Partial<Bringing> = {}): Bringing => ({ calendar: 'work', zone: 'UTC', ask, onShare: () => undefined, isStopped: () => false, wait: () => Promise.resolve(), ...more })

test('a file is asked for part by part and the sum tells why something is missing', async () => {
  const shares: number[] = []
  const ask = vi.fn<Ask>(answer)
  const done = await bring(how(ask, { onShare: (share) => shares.push(share) }))
  expect(done).toEqual({ isWhole: true, sum: { added: 30, updated: 0, skipped: 5, why: { ...why, broken: 3, large: 2 } } })
  expect(ask.mock.calls).toEqual([['/calendars/work/import/plan', {}], ...parts.map((spans) => ['/calendars/work/import/part', { zones, spans }])])
  expect(shares).toEqual([1 / 3, 2 / 3, 1])
})

test('a part without an answer is asked for again, and what never answers ends the import', async () => {
  let failures = 2
  const done = await bring(how(async (path, body) => (path.endsWith('/part') && failures-- > 0 ? null : answer(path, body))))
  expect(done.sum.added).toBe(30)
  await expect(bring(how(async () => null))).rejects.toThrow('no answer')
})

test('closing stops after the part that runs', async () => {
  const ask = vi.fn<Ask>(answer)
  const done = await bring(how(ask, { isStopped: () => ask.mock.calls.length > 1 }))
  expect(done).toMatchObject({ isWhole: false, sum: { added: 10 } })
  expect(ask).toHaveBeenCalledTimes(2)
})

test('a table comes in pieces and is read as one', async () => {
  const pieces = ['Subject,Start Date\nRowing,3/1', '/2027\n']
  const ask = vi.fn<Ask>(async (path, body) => {
    if (path.endsWith('/plan')) return { ...plan, isCalendar: false, parts: [] }
    const first = JSON.stringify(body) === '{"from":0}'
    return { text: pieces[first ? 0 : 1], next: first ? 29 : null }
  })
  await expect(bring(how(ask, { isStopped: () => ask.mock.calls.length > 2 }))).resolves.toMatchObject({ isWhole: false })
  expect(ask.mock.calls.slice(1)).toEqual([['/import/text', { from: 0 }], ['/import/text', { from: 29 }]])
})
