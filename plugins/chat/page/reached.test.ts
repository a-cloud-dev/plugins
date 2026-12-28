import { expect, test } from 'vitest'
import { reaching } from '../surface/talk/reached.ts'

const typed = (key: string, held = {}) => Object.assign(new Event('keydown'), { key, ...held })

test('single letters act on a message only when it was reached with keys, not after a click', () => {
  const place = new EventTarget()
  const reached = reaching(place)
  place.dispatchEvent(new Event('mousedown'))
  place.dispatchEvent(typed('p'))
  expect(reached.byKeys()).toBe(false)
  place.dispatchEvent(typed('ArrowUp'))
  expect(reached.byKeys()).toBe(true)
  place.dispatchEvent(typed('p'))
  expect(reached.byKeys()).toBe(true)
  place.dispatchEvent(new Event('mousedown'))
  expect(reached.byKeys()).toBe(false)
  reached.now()
  expect(reached.byKeys()).toBe(true)
})
