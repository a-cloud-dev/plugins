import { describe, expect, test } from 'vitest'
import { isMenuBarTrigger } from './menuBarKeys'

const base = { key: 'F10', ctrlKey: false, metaKey: false, altKey: false, shiftKey: false }

describe('menu bar keys', () => {
  test('F10 alone reaches the menu bar', () => {
    expect(isMenuBarTrigger(base)).toBe(true)
  })

  test('F10 with a modifier is left to the browser', () => {
    expect(isMenuBarTrigger({ ...base, shiftKey: true })).toBe(false)
    expect(isMenuBarTrigger({ ...base, ctrlKey: true })).toBe(false)
  })

  test('other keys do not', () => {
    expect(isMenuBarTrigger({ ...base, key: 'F9' })).toBe(false)
  })
})
