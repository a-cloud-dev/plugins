import { expect, test } from 'vitest'
import { keyOf } from '../surface/talk/keys.ts'
import { isKnown, quickOf, withSign } from './shared/emoji.ts'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

test('three signs are offered from the first day', () => {
  expect(quickOf('')).toEqual(['👍', '❤️', '😂'])
})

test('a sign used last comes first and the oldest goes', () => {
  expect(quickOf(withSign('', '🚢'))).toEqual(['🚢', '👍', '❤️'])
  expect(quickOf(withSign(withSign('', '🚢'), '⚓'))).toEqual(['⚓', '🚢', '👍'])
})

test('a sign that is offered already keeps its place under the mouse', () => {
  expect(quickOf(withSign('', '❤️'))).toEqual(['👍', '❤️', '😂'])
})

test('what is remembered wrongly does not show', () => {
  expect(quickOf('👍 👍 👍')).toEqual(['👍', '❤️', '😂'])
  expect(quickOf(`${'x'.repeat(400)} 🚢`)).toEqual(['🚢', '👍', '❤️'])
  expect(isKnown('👩‍👩‍👧')).toBe(true)
})

test('a call is accepted in one way, and nothing speaks of picture or sound but the sentence that says there is none', () => {
  expect(keyOf({ key: 'A', code: 'KeyA', ctrlKey: false, metaKey: false, altKey: true, shiftKey: true })).toBe('accept')
  expect(keyOf({ key: 'S', code: 'KeyS', ctrlKey: false, metaKey: false, altKey: true, shiftKey: true })).toBeNull()
  const promising = Object.entries({ ...en, ...Object.fromEntries(Object.entries(de).map(([key, text]) => [`${key} de`, text])) }).filter(([key, text]) => /video|audio|camera|kamera|microphone|mikrofon|mute all|alle anderen stumm/i.test(text) && !key.startsWith('call.soonAbout'))
  expect(promising).toEqual([])
})
