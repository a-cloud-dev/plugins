import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { Store } from '../core/store.ts'
import { PlaceKeeper } from '../pdf/place.ts'

beforeEach(() => void vi.useFakeTimers())
afterEach(() => void vi.useRealTimers())

test('the page is told when reading rests there, once, and at once when leaving', async () => {
  const tell = vi.fn()
  const frame = new Store({ page: 3 })
  const keeper = new PlaceKeeper(frame, tell, 3)
  const leave = keeper.start()

  for (const page of [4, 5, 6]) {
    frame.set({ page })
    await vi.advanceTimersByTimeAsync(300)
  }
  expect(tell).not.toHaveBeenCalled()
  await vi.advanceTimersByTimeAsync(1500)
  frame.set({ page: 6 })
  await vi.advanceTimersByTimeAsync(5000)
  expect(tell.mock.calls).toEqual([[6]])

  frame.set({ page: 9 })
  keeper.now()
  await vi.advanceTimersByTimeAsync(5000)
  leave()
  frame.set({ page: 12 })
  await vi.advanceTimersByTimeAsync(5000)

  expect(tell.mock.calls).toEqual([[6], [9]])
})
