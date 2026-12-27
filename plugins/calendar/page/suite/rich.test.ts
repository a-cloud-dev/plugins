import { expect, test } from 'vitest'
import { isFormatted, plainOf } from '@/app/text/rich'
import { docOf, htmlOfDoc } from './rich.ts'

const bullet = (level: number, text = '•') => ({ list: { numId: null, level, kind: 'bullet', format: 'bullet', text } })
const paragraph = (text: string, attrs?: object) => ({ type: 'paragraph', ...(attrs ? { attrs } : {}), content: [{ type: 'text', text }] })

test('formatted text keeps its marks, links and lists', () => {
  expect(docOf('<p>See <b>the <i>plan</i></b></p><ul><li>one</li><li><a href="https://a.example/x">two</a></li></ul>')).toEqual({
    type: 'doc',
    content: [
      { type: 'paragraph', content: [{ type: 'text', text: 'See ' }, { type: 'text', text: 'the ', marks: [{ type: 'bold' }] }, { type: 'text', text: 'plan', marks: [{ type: 'bold' }, { type: 'italic' }] }] },
      paragraph('one', bullet(0)),
      { type: 'paragraph', attrs: bullet(0), content: [{ type: 'text', text: 'two', marks: [{ type: 'link', attrs: { href: 'https://a.example/x' } }] }] },
    ],
  })
})

test('an address in plain words becomes a link, a script leaves nothing', () => {
  expect(docOf('Look at https://a.example/plan.<script>alert(1)</script>').content?.[0]?.content?.[1]).toEqual({ type: 'text', text: 'https://a.example/plan', marks: [{ type: 'link', attrs: { href: 'https://a.example/plan' } }] })
  expect(docOf('')).toEqual({ type: 'doc', content: [{ type: 'paragraph' }] })
})

test('a list in a list and a ticked line stand where they stood', () => {
  expect(docOf('<ul><li>one<ul><li>☑ inside</li></ul></li><li>two</li></ul>').content).toEqual([paragraph('one', bullet(0)), paragraph('inside', bullet(1, '☑')), paragraph('two', bullet(0))])
})

test.each([
  '<p>See <b>the </b><b><i>plan</i></b></p><p><br></p><p>Bye</p>',
  '<ul><li>one<ul><li>☑ inside</li></ul></li><li>two</li></ul><ol><li>first</li></ol>',
  '<p>one<br>two</p><p><a href="https://a.example/x">there</a> <s>and</s> <u>back</u></p>',
])('what is read is written as it was: %s', (html) => {
  expect(htmlOfDoc(docOf(html))).toBe(html)
})

test('plain words with an address stay plain, line for line', () => {
  const html = htmlOfDoc(docOf('one<br><br>https://a.example/plan'))
  expect(isFormatted(html)).toBe(false)
  expect(plainOf(html)).toBe('one\n\nhttps://a.example/plan')
})

test('a heading becomes a strong line and what is no text leaves nothing', () => {
  const doc = { type: 'doc', content: [{ type: 'heading', attrs: { level: 2 }, content: [{ type: 'text', text: 'Plan' }] }, { type: 'pageBreak' }] }
  expect(htmlOfDoc(doc)).toBe('<p><b>Plan</b></p><p><br></p>')
  expect(htmlOfDoc(null)).toBe('')
})
