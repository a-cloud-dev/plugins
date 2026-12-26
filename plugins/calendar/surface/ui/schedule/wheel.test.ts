import { expect, test } from 'vitest'
import { RESTING, turned, type Turn } from './wheel'

const run = (turns: readonly Partial<Turn>[]) => {
  let memory = RESTING
  return turns.map((turn) => {
    const next = turned(memory, { deltaX: 0, deltaY: 0, at: 0, ctrlKey: false, ...turn })
    memory = next.memory
    return next.step
  })
}

test('every notch of a wheel goes one month on or back', () => {
  expect(run([{ deltaY: 120, at: 0 }, { deltaY: 120, at: 300 }, { deltaY: -120, at: 600 }])).toEqual([1, 1, -1])
})

test('one swipe on a touch pad goes one month, however long it glides', () => {
  const glide = Array.from({ length: 40 }, (_, index) => ({ deltaY: 30, at: index * 16 }))
  expect(run(glide).filter((step) => step !== 0)).toEqual([1])
  expect(run([...glide, ...glide.map((turn) => ({ ...turn, at: turn.at + 1200 }))]).filter((step) => step !== 0)).toEqual([1, 1])
})

test('zooming and turning sideways change nothing', () => {
  expect(run([{ deltaY: 120, ctrlKey: true }, { deltaX: 200, deltaY: 120, at: 400 }])).toEqual([0, 0])
})
