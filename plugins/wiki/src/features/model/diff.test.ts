import { describe, expect, it } from 'vitest'
import { diffLines, linesOf } from './diff'

describe('diffLines', () => {
  it('marks added and removed blocks and keeps unchanged ones', () => {
    const result = diffLines(['a', 'b', 'c'], ['a', 'c', 'd'])
    expect(result).toEqual([
      { kind: 'same', text: 'a' },
      { kind: 'removed', text: 'b' },
      { kind: 'same', text: 'c' },
      { kind: 'added', text: 'd' },
    ])
  })

  it('reads text blocks from a document model including nested panels', () => {
    const model = { doc: { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: 'Hello' }] }, { type: 'panel', content: [{ type: 'paragraph', content: [{ type: 'text', text: 'Inside' }] }] }] } }
    expect(linesOf(model)).toEqual(['Hello', 'Inside'])
  })
})
