import { expect, test } from 'vitest'
import { hasStep, isStep } from './history.ts'

test('undo and redo stand still while there is nothing to take back', () => {
  expect(hasStep({ undo: null, redo: null }, 'edit.undo')).toBe(false)
  expect(hasStep({ undo: 'Typing', redo: null }, 'edit.undo')).toBe(true)
  expect(hasStep({ undo: 'Typing', redo: null }, 'edit.redo')).toBe(false)
  expect(['edit.undo', 'edit.redo', 'edit.copy'].map(isStep)).toEqual([true, true, false])
})
