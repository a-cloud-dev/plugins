import { describe, expect, test } from 'vitest'
import { labelAtom, labelSignal, labelTitle } from './labels'

describe('labels', () => {
  test('a typed name becomes a lower case word the server accepts', () => {
    expect(labelAtom('  Big   Deal ')).toBe('big-deal')
    expect(labelTitle('big-deal_2')).toBe('big deal 2')
  })

  test('the same label always gets the same colour', () => {
    expect(labelSignal('urgent')).toBe(labelSignal('urgent'))
  })
})
