import { describe, expect, it } from 'vitest'
import { mended, reachable } from './mending.ts'

describe('what a person changed in a text', () => {
  it('names only the letters that are others', () => {
    expect(mended('Das ist ein Fehlerr.', 'Das ist ein Fehler.')).toEqual({ start: 18, old: 'r', new: '' })
    expect(mended('Dass ist gut', 'Das ist gut')).toEqual({ start: 3, old: 's', new: '' })
    expect(mended('gleich', 'gleich')).toBeNull()
  })
  it('takes the letter before along when something is only put in, so that its look is kept', () => {
    expect(mended('Schiffahrt', 'Schifffahrt')).toEqual({ start: 5, old: 'f', new: 'ff' })
    expect(mended('ut', 'gut')).toEqual({ start: 0, old: 'u', new: 'gu' })
  })
  it('counts signs, not halves of them, and leaves pictures in the text alone', () => {
    expect(mended('😀 Hllo', '😀 Hallo')).toEqual({ start: 2, old: 'H', new: 'Ha' })
    expect(mended('\uFFFCut', '\uFFFCgut')).toEqual({ start: 1, old: 'u', new: 'gu' })
  })
})

it('a change is widened until a search from the left arrives at it', () => {
  const widened = (text: string, start: number, old: string) => reachable(text, { start, old, new: 'x' })
  expect(widened('ein Fluss', 7, 'ss')).toEqual({ start: 7, old: 'ss', new: 'x' })
  expect(widened('sss', 1, 'ss')).toEqual({ start: 0, old: 'sss', new: 'sx' })
  expect(widened('a ssss', 3, 'ss')).toEqual({ start: 2, old: 'sss', new: 'sx' })
})
