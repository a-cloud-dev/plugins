import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { keeperOf } from './keeper'

beforeEach(() => void vi.useFakeTimers())
afterEach(() => void vi.useRealTimers())

test('a save on its way holds the page although the editor is closed already', () => {
  const said: boolean[] = []
  const hold = keeperOf((isUnsaved) => said.push(isUnsaved))
  const closeEditor = hold()
  closeEditor()
  const saved = hold()
  vi.advanceTimersByTime(5000)
  expect(said).toEqual([true])
  saved()
  vi.advanceTimersByTime(5000)
  expect(said).toEqual([true, false])
})

test('whoever lets go twice does not let go for somebody else', () => {
  const said: boolean[] = []
  const hold = keeperOf((isUnsaved) => said.push(isUnsaved))
  const first = hold()
  hold()
  first()
  first()
  vi.advanceTimersByTime(5000)
  expect(said).toEqual([true])
})
