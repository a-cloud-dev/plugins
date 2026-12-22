import { describe, expect, it } from 'vitest'
import type { ContactSummary } from '@/types/api'
import { NONE, addMany, dropMany, labelState, toggle } from './selection'

function contact(id: string, labels: string[] = []): ContactSummary {
  return { id, uid: id, addressBookId: 'b', etag: 'e', fullName: id, organization: '', email: null, phone: null, labels, isFavorite: false, hasPhoto: false }
}

describe('selection', () => {
  it('toggles without touching the old selection', () => {
    const one = toggle(NONE, contact('a'))
    expect(one.size).toBe(1)
    expect(NONE.size).toBe(0)
    expect(toggle(one, contact('a')).size).toBe(0)
  })

  it('adds and drops many', () => {
    const many = addMany(NONE, [contact('a'), contact('b'), contact('c')])
    expect([...dropMany(many, new Set(['b'])).keys()]).toEqual(['a', 'c'])
  })

  it('reports a label as all, some or none', () => {
    const selection = addMany(NONE, [contact('a', ['x']), contact('b', ['x']), contact('c')])
    expect(labelState(selection, 'x')).toBe('mixed')
    expect(labelState(selection, 'y')).toBe(false)
    expect(labelState(addMany(NONE, [contact('a', ['x'])]), 'x')).toBe(true)
  })
})
