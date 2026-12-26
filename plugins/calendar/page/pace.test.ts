import { expect, test } from 'vitest'
import { calmed, gateOf } from './pace.ts'

function clock() {
  let time = 0
  const held: Array<{ at: number; go: () => void }> = []
  const settle = async () => {
    for (let turn = 0; turn < 20; turn++) await Promise.resolve()
  }
  return {
    now: () => time,
    wait: (ms: number) => new Promise<void>((go) => held.push({ at: time + ms, go })),
    pass: async (ms: number) => {
      const end = time + ms
      await settle()
      for (let next = held.sort((a, b) => a.at - b.at)[0]; next && next.at <= end; next = held.sort((a, b) => a.at - b.at)[0]) {
        held.shift()
        time = next.at
        next.go()
        await settle()
      }
      time = end
    },
  }
}

test('no window ever holds more calls than allowed, and none is lost', async () => {
  const time = clock()
  const gate = gateOf(5, 1000, time)
  const times: number[] = []
  for (let index = 0; index < 23; index++) void gate().then(() => times.push(time.now()))
  await time.pass(500)
  expect(times.length).toBe(5)
  await time.pass(9000)
  expect(times.length).toBe(23)
  expect(times.every((at) => times.filter((other) => other > at - 1000 && other <= at).length <= 5)).toBe(true)
})

test('many changes at once are told first and last, never more often', async () => {
  const time = clock()
  const told: number[] = []
  const tell = calmed(() => told.push(time.now()), 2500, time)
  for (let index = 0; index < 30; index++) {
    tell()
    await time.pass(200)
  }
  await time.pass(5000)
  expect(told).toEqual([0, 2500, 5000, 7500])
  tell()
  expect(told.length).toBe(5)
})
