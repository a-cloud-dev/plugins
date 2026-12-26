import type { KeyboardEvent } from 'react'
import { expect, test } from 'vitest'
import { onSaveKeys } from './keys'

function press(key: string, held: { ctrlKey?: boolean; metaKey?: boolean } = {}) {
  const seen = { saved: 0, prevented: 0 }
  const event = { key, ctrlKey: false, metaKey: false, ...held, preventDefault: () => { seen.prevented += 1 } }
  onSaveKeys(() => { seen.saved += 1 })(event as unknown as KeyboardEvent<HTMLElement>)
  return seen
}

test('a window of settings is saved with the save key and never with Enter alone', () => {
  expect(press('s', { ctrlKey: true })).toEqual({ saved: 1, prevented: 1 })
  expect(press('s', { metaKey: true })).toEqual({ saved: 1, prevented: 1 })
  expect(press('Enter', { ctrlKey: true })).toEqual({ saved: 1, prevented: 1 })
  expect(press('Enter')).toEqual({ saved: 0, prevented: 0 })
  expect(press('s')).toEqual({ saved: 0, prevented: 0 })
})
