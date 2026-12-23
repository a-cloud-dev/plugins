import { expect, test } from 'vitest'
import { Pace } from '../core/pace.ts'

const HOUR = 3_600_000

function saved(bytes: number, minutes: number): { saves: number; most: number; sum: number } {
  const pace = new Pace()
  const all: number[] = []
  for (let now = 0; now < minutes * 60_000; now += 2000) {
    if (pace.wait(now) > 0) continue
    pace.add(bytes, now)
    all.push(now)
  }
  const most = Math.max(...all.map((at) => all.filter((other) => other >= at && other < at + HOUR).length))
  return { saves: all.length, most, sum: most * bytes }
}

test('the first saves of an hour do not wait', () => {
  const pace = new Pace()
  for (let at = 0; at < 10; at += 1) pace.add(1000, at * 2000)

  expect(pace.wait(20_000)).toBe(0)
})

test('three hours of typing stay below what may wait on the server', () => {
  const { saves, most } = saved(100_000, 180)

  expect(most).toBeLessThanOrEqual(38)
  expect(saves).toBeGreaterThan(60)
})

test('large files are saved less often', () => {
  expect(saved(30 * 1024 * 1024, 60).sum).toBeLessThanOrEqual(256 * 1024 * 1024)
})
