import { afterEach, expect, test, vi } from 'vitest'
import { keepFocus } from '../surface/talk/ready.ts'

afterEach(() => vi.unstubAllGlobals())

const isKept = (hasFocus: boolean): boolean => {
  vi.stubGlobal('document', { hasFocus: () => hasFocus })
  const preventDefault = vi.fn()
  keepFocus({ preventDefault })
  return preventDefault.mock.calls.length === 1
}

test('a tool leaves the focus in the text that is being written', () => {
  expect(isKept(true)).toBe(true)
})

test('the first click into the area gives it the focus, else the cloud opens no menu for it', () => {
  expect(isKept(false)).toBe(false)
})
