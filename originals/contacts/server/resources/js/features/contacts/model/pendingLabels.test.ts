import { describe, expect, it } from 'vitest'
import { mergeLabels, parseLabels } from './pendingLabels'

describe('pending labels', () => {
  it('reads only strings and survives broken text', () => {
    expect(parseLabels('["a",1,"b"]')).toEqual(['a', 'b'])
    expect(parseLabels('nope')).toEqual([])
    expect(parseLabels('{"a":1}')).toEqual([])
  })

  it('merges server labels with local empty ones, sorted and unique', () => {
    expect(mergeLabels(['Work', 'Family'], ['Club', 'Work'])).toEqual(['Club', 'Family', 'Work'])
  })
})
