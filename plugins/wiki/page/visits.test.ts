import { expect, test } from 'vitest'
import { patient } from './shared/visits.ts'

test('an action waits while another one is under way', async () => {
  const answers: Record<string, string>[] = [{ visit: 'busy' }, { visit: 'busy' }, {}]
  let rests = 0
  const errors = await patient(async () => answers.shift() ?? { visit: 'too often' }, async () => void (rests += 1))
  expect([errors, rests, answers.length]).toEqual([{}, 2, 0])
})

test('an action gives up in the end and tells why', async () => {
  let tries = 0
  const busy = async () => {
    tries += 1
    return { visit: 'busy' }
  }
  expect([await patient(busy, async () => undefined), tries]).toEqual([{ visit: 'busy' }, 6])
  expect(await patient(async () => ({ title: 'Taken' }), async () => undefined)).toEqual({ title: 'Taken' })
})
