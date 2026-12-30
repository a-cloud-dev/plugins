import { describe, expect, it } from 'vitest'
import { isSign } from '../tools/cheers.ts'
import menus from '../tools/menus.ts?raw'
import { pinsOf } from '../tools/talk.ts'

const KEYS = /^((mod\+)?((alt\+)?(shift\+)?|shift\+alt\+)(enter|escape|tab|space|delete|arrows|up|down|left|right|f\d{1,2}|[^\s+])|\+)( [a-z0-9])?$/

describe('talking', () => {
  it('takes only pins with a place from the page', () => {
    const spot = { x: 1, y: 2, thing: 'a', across: 0.5, down: 1 }
    const { pins, thread } = pinsOf({ pins: [{ id: 3, author: 'Mara', count: 2, ...spot }, 'odd'], thread: 3, spot: null })

    expect(pins).toEqual([{ id: 3, author: 'Mara', count: 2, ...spot }])
    expect(thread).toBe(3)
    expect(pinsOf('odd')).toEqual({ pins: [], thread: null, spot: null })
  })

  it('shows signs of others and never their words', () => {
    expect(['👍', '❤️', '🇪🇺', '👩‍💻', '1️⃣'].map(isSign)).toEqual([true, true, true, true, true])
    expect(['yes', '', '<b>', '👍 hello', '👍'.repeat(40), 7, null].map(isSign)).toEqual(Array(7).fill(false))
  })
})

describe('the menus', () => {
  it('name keys the cloud knows', () => {
    const named = [...menus.matchAll(/keys: '([^']+)'/g)].flatMap(([, keys]) => keys ?? [])

    expect(named.length).toBeGreaterThan(3)
    expect(named.filter((keys) => !KEYS.test(keys))).toEqual([])
  })
})
