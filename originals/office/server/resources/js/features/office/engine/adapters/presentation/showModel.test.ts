import { describe, expect, test } from 'vitest'
import { firstShown, showKey, stepSlide } from './showModel'

const slides = [false, true, false, false].map((hidden, id) => ({ id, name: `s${id}`, hidden }))

describe('slide show navigation', () => {
  test('hidden slides are skipped in both directions and the ends stay put', () => {
    expect(stepSlide(slides, 0, 1)).toBe(2)
    expect(stepSlide(slides, 2, -1)).toBe(0)
    expect(stepSlide(slides, 3, 1)).toBe(3)
    expect(stepSlide(slides, 0, -1)).toBe(0)
  })

  test('a show that starts on a hidden slide moves to the next shown one', () => {
    expect(firstShown(slides, 1)).toBe(2)
    expect(firstShown(slides, 3)).toBe(3)
  })

  test('arrow, page, space and enter keys move, escape leaves', () => {
    expect(showKey('ArrowRight')).toBe('next')
    expect(showKey(' ')).toBe('next')
    expect(showKey('PageUp')).toBe('previous')
    expect(showKey('Escape')).toBe('exit')
    expect(showKey('a')).toBeNull()
  })
})
