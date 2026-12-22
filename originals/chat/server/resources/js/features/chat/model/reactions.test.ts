import { describe, expect, test } from 'vitest'
import { reactionOf } from '../fixtures'
import { afterToggle, orderReactions, reactionNames } from './reactions'

describe('reactions', () => {
  test('toggling adds your own reaction and counts it', () => {
    expect(afterToggle(reactionOf('👍', 2))).toEqual(reactionOf('👍', 3, true))
  })

  test('toggling your own reaction removes it and drops the chip at zero', () => {
    expect(afterToggle(reactionOf('👍', 2, true))).toEqual(reactionOf('👍', 1))
    expect(afterToggle(reactionOf('👍', 1, true))).toBeNull()
  })

  test('the most used reaction comes first and ties keep a stable order', () => {
    expect(orderReactions([reactionOf('🎉', 1), reactionOf('👍', 3), reactionOf('❤️', 1)]).map((reaction) => reaction.key)).toEqual(['👍', '❤️', '🎉'])
  })

  test('the title lists names and counts the rest', () => {
    expect(reactionNames(reactionOf('👍', 7, false, ['A', 'B', 'C', 'D', 'E', 'F', 'G']), 'You')).toBe('A, B, C, D, E +2')
    expect(reactionNames(reactionOf('👍', 1, true, []), 'You')).toBe('You')
  })
})
