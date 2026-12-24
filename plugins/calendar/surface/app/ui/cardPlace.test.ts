import { describe, expect, it } from 'vitest'
import { cardPlace } from './cardPlace'

describe('the place of a card', () => {
  const at = { x: 120, y: 600 }

  it('is beside the click where there is room', () => {
    expect(cardPlace(at, 'left', false, false, 800)).toEqual({ at, side: 'left' })
  })

  it('is at the lower edge of a phone, so that all of it can be reached', () => {
    expect(cardPlace(at, 'right', true, false, 800)).toEqual({ at: { x: 8, y: 800 }, side: 'top' })
  })

  it('is high on a phone when one writes in it, above the keyboard and below a message', () => {
    expect(cardPlace(at, 'right', true, true, 800)).toEqual({ at: { x: 8, y: 76 }, side: 'bottom' })
  })
})
