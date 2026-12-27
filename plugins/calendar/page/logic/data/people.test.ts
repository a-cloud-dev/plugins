import { expect, test } from 'vitest'
import { joinBusy } from './people'

const span = (startMs: number, endMs: number) => ({ startMs, endMs, status: 'busy' as const })

test('two spans give each time once, and nothing of people who do not share', () => {
  const times = joinBusy([{ id: 'ben', visible: true, intervals: [span(5, 6)] }, { id: 'mia', visible: false, intervals: [] }, { id: 'ben', visible: true, intervals: [span(1, 2), span(5, 6)] }])
  expect(times.get('ben')?.map(({ start }) => start)).toEqual([1, 5])
  expect(times.has('mia')).toBe(false)
})
