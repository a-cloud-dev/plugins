import { describe, expect, test } from 'vitest'
import { linkParts } from './chatText'

describe('chat text', () => {
  test('splits text into plain parts and http links only', () => {
    expect(linkParts('see https://a.example/x?y=1, then <b>hi</b> javascript:alert(1) ftp://z.example')).toEqual([
      { text: 'see ', href: null },
      { text: 'https://a.example/x?y=1', href: 'https://a.example/x?y=1' },
      { text: ', then <b>hi</b> javascript:alert(1) ftp://z.example', href: null },
    ])
    expect(linkParts('')).toEqual([])
  })
})
