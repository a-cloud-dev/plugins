import { describe, expect, test } from 'vitest'
import { returnPath } from './returnPath'

describe('returnPath', () => {
  test('selects the file in its folder', () => {
    expect(returnPath(4, 17)).toBe('/files/folders/4?select=17')
  })

  test('selects the file at the root when no parent is supplied', () => {
    expect(returnPath(undefined, 17)).toBe('/files?select=17')
  })
})
