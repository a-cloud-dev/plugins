import { describe, expect, it } from 'vitest'
import { SseParser } from './collabSse'

describe('SseParser', () => {
  it('assembles messages across chunks and skips comments', () => {
    const parser = new SseParser()
    expect(parser.push(': keep-alive\n\nevent: update\nda')).toEqual([])
    const found = parser.push('ta: {"a":1}\nid: 7\n\nevent: update\r\ndata: two\r\n\r\n')
    expect(found).toEqual([
      { event: 'update', data: '{"a":1}', id: '7' },
      { event: 'update', data: 'two', id: null },
    ])
  })
})
