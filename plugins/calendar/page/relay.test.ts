import { expect, test } from 'vitest'
import { isAsk, relay } from './relay.ts'

const ask = { id: 7, method: 'put' as const, path: '/settings', body: {} }
const now = () => Promise.resolve()
type Call = Parameters<typeof relay>[0]
const answers = (...errors: Record<string, string>[]) => {
  let asked = 0
  const call = (() => Promise.resolve({ data: { asked: ++asked }, errors: errors[asked - 1] ?? {} })) as unknown as Call
  return { call, count: () => asked }
}

test('an answer carries the number of its question', async () => {
  expect(await relay(answers().call, ask, undefined, now)).toEqual({ id: 7, data: { asked: 1 } })
})

test('a busy server is asked again, a refusal is told', async () => {
  const busy = answers({ visit: 'busy' }, { visit: 'busy' })
  expect(await relay(busy.call, ask, undefined, now)).toEqual({ id: 7, data: { asked: 3 } })
  const refused = answers({ name: 'needed' })
  expect(await relay(refused.call, ask, undefined, now)).toEqual({ id: 7, refused: 'needed' })
  expect(refused.count()).toBe(1)
})

test('only questions in the known form are passed on', () => {
  expect(isAsk(ask)).toBe(true)
  expect(isAsk({ ...ask, method: 'patch' })).toBe(false)
  expect(isAsk({ ...ask, path: 'https://example.org' })).toBe(false)
})
