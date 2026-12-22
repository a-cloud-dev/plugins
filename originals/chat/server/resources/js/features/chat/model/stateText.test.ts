import { describe, expect, test } from 'vitest'
import { chatTranslator } from '../messages'
import { stateText } from './stateText'

const t = chatTranslator('en')

describe('stateText', () => {
  test('membership and room changes are localised with the actor in front', () => {
    expect(stateText('join', 'Anna', t)).toBe('Anna joined the room')
    expect(stateText('invite|Bob Stone', 'Anna', t)).toBe('Anna invited Bob Stone')
    expect(stateText('topic|Plans|2027', 'Anna', t)).toBe('Anna changed the topic to Plans|2027')
  })

  test('an emptied topic reads as cleared', () => {
    expect(stateText('topic|', 'Anna', t)).toBe('Anna cleared the topic')
  })

  test('a removal names the removed person only and an unknown code is shown as it is', () => {
    expect(stateText('removed|Bob', 'Anna', t)).toBe('Bob was removed')
    expect(stateText('flux', 'Anna', t)).toBe('Anna flux')
  })

  test('the German catalogue localises the same codes', () => {
    expect(stateText('leave', 'Anna', chatTranslator('de'))).toBe('Anna hat den Raum verlassen')
  })
})
