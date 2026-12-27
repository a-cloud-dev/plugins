import { expect, test } from 'vitest'
import { docOf } from './rich.ts'

test('formatted text keeps its marks, links and lists', () => {
  expect(docOf('<p>See <b>the <i>plan</i></b></p><ul><li>one</li><li><a href="https://a.example/x">two</a></li></ul>')).toEqual({
    type: 'doc',
    content: [
      { type: 'paragraph', content: [{ type: 'text', text: 'See ' }, { type: 'text', text: 'the ', marks: [{ type: 'bold' }] }, { type: 'text', text: 'plan', marks: [{ type: 'bold' }, { type: 'italic' }] }] },
      {
        type: 'bulletList',
        content: [
          { type: 'listItem', content: [{ type: 'paragraph', content: [{ type: 'text', text: 'one' }] }] },
          { type: 'listItem', content: [{ type: 'paragraph', content: [{ type: 'text', text: 'two', marks: [{ type: 'link', attrs: { href: 'https://a.example/x' } }] }] }] },
        ],
      },
    ],
  })
})

test('an address in plain words becomes a link, a script leaves nothing', () => {
  expect(docOf('Look at https://a.example/plan.<script>alert(1)</script>').content?.[0]?.content?.[1]).toEqual({ type: 'text', text: 'https://a.example/plan', marks: [{ type: 'link', attrs: { href: 'https://a.example/plan' } }] })
  expect(docOf('')).toEqual({ type: 'doc', content: [{ type: 'paragraph' }] })
})
