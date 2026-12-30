import { afterEach, expect, test, vi } from 'vitest'
import { loadingOf } from '../map/loading.ts'

afterEach(() => vi.useRealTimers())

test('many pictures are asked for one after the other, each once, and a lost one is left alone', async () => {
  vi.useFakeTimers()
  const asked: string[] = []
  const shown: string[] = []
  const loading = loadingOf(async (name) => {
    asked.push(name)
    if (name === '3') throw new Error('gone')
    return new ArrayBuffer(1)
  })
  const wish = (at: number) => ({ key: `${at}.1`, name: String(at), show: () => shown.push(String(at)), isInSight: () => true })
  for (let at = 0; at < 200; at += 1) loading.want(wish(at))

  await vi.advanceTimersByTimeAsync(1000)
  expect(asked.length).toBeLessThan(70)
  await vi.advanceTimersByTimeAsync(5000)
  expect(asked.length).toBe(200)
  expect(shown.length).toBe(199)

  loading.want(wish(3))
  loading.want(wish(4))
  await vi.advanceTimersByTimeAsync(1000)
  expect(asked.length).toBe(200)
  expect(shown.at(-1)).toBe('4')
})

test('what is out of sight again is not asked for any more', async () => {
  vi.useFakeTimers()
  const asked: string[] = []
  const loading = loadingOf(async (name) => {
    asked.push(name)
    return new ArrayBuffer(1)
  })
  loading.want({ key: 'a', name: 'a', show: () => undefined, isInSight: () => false })
  await vi.advanceTimersByTimeAsync(1000)
  expect(asked).toEqual([])
})
