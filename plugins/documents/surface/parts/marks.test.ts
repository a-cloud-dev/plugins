import { expect, test } from 'vitest'
import { type Grey, greyOf, isEmpty, isSeparator } from './marks.ts'

const CODE = 'BaAbAdCaCaBaAaAcBcBaCcAaAcAcBaBcAaAcBaCcAaAaCaDaBcCaAaB'
const [WIDE, TALL] = [900, 1200]

function sheet(draw: (dark: (left: number, top: number, wide: number, tall: number) => void) => void): Grey {
  const light = new Uint8ClampedArray(WIDE * TALL)
  for (let at = 0; at < light.length; at += 1) light[at] = 225 + ((at * 7919) % 23)
  draw((left, top, wide, tall) => {
    for (let y = top; y < top + tall; y += 1) light.fill(40, y * WIDE + left, y * WIDE + left + wide)
  })
  return { light, width: WIDE, height: TALL }
}

const coded = (code: string) =>
  sheet((dark) => {
    let left = 200
    for (const letter of code) {
      const wide = 2 * (letter.toUpperCase().charCodeAt(0) - 64)
      if (letter === letter.toUpperCase()) dark(left, 300, wide, 90)
      left += wide
    }
  })

test('a sheet with nothing on it is empty, also with specks and punched holes', () => {
  const used = sheet((dark) => {
    for (let at = 0; at < 30; at += 1) dark(100 + ((at * 131) % 700), 60 + at * 35, 2, 2)
    dark(40, 400, 28, 28)
    dark(40, 760, 28, 28)
  })
  expect(isEmpty(sheet(() => undefined))).toBe(true)
  expect(isEmpty(used)).toBe(true)
  expect(isSeparator(used)).toBe(false)
})

test('one short word is enough to be written on, and a black sheet is not empty', () => {
  const word = sheet((dark) => [0, 1, 2].forEach((at) => dark(400 + at * 14, 1100, 5, 14)))
  expect(isEmpty(word)).toBe(false)
  expect(isEmpty({ light: new Uint8ClampedArray(WIDE * TALL), width: WIDE, height: TALL })).toBe(false)
})

test('a separator sheet is known by its code and no other code is taken for one', () => {
  const other = `${CODE.slice(0, 6)}${CODE.slice(12, 18)}${CODE.slice(12)}`
  expect(isSeparator(coded(CODE))).toBe(true)
  expect(isSeparator(coded(other))).toBe(false)
  expect(isEmpty(coded(CODE))).toBe(false)
})

test('the light of a colour is what the eye sees', () => {
  const { light } = greyOf({ data: new Uint8ClampedArray([255, 255, 255, 255, 0, 0, 0, 255, 0, 255, 0, 255]), width: 3, height: 1 })
  expect([...light]).toEqual([255, 0, 149])
})
