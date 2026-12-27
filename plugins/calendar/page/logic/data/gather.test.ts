import { expect, test, vi } from 'vitest'
import { gather } from './gather'
import type { Ask } from './patient'

test('a large export is gathered step by step and tells how far it is', async () => {
  const shares: number[] = []
  const answers = [{ id: 7, share: 0.4 }, null, { id: 7, share: 0.8 }, { id: 7, share: 1 }]
  const ask = vi.fn<Ask>(async () => answers.shift())
  const path = await gather({ calendar: null, ask, onShare: (share) => shares.push(share), wait: () => Promise.resolve() })
  expect(path).toBe('/exports/7')
  expect(shares).toEqual([0.4, 0.8])
  expect(ask.mock.calls).toEqual([['/exports', { calendar: null }], ['/exports/7', {}], ['/exports/7', {}], ['/exports/7', {}]])
})
