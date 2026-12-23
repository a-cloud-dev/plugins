import { expect, test } from 'vitest'
import { isDark } from './theme'

test('the background decides, because the host may call a dark page light', () => {
  expect(isDark({ dark: false, tokens: { background: '#1d1e21' } })).toBe(true)
  expect(isDark({ dark: true, tokens: { background: '#ffffff' } })).toBe(false)
})

test('without a background the word of the host counts', () => {
  expect(isDark({ dark: true, tokens: {} })).toBe(true)
  expect(isDark({ dark: false, tokens: { background: 'canvas' } })).toBe(false)
})
