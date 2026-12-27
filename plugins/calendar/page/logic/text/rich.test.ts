import fc from 'fast-check'
import { expect, test } from 'vitest'
import { cleanHtml, htmlOfPlain, isFormatted, plainOf, richOf } from './rich'

test('only known tags and safe links are left', () => {
  expect(cleanHtml('<b onclick="x()">Hi</b><script>alert(1)</script><img src=x onerror=alert(1)>')).toBe('<b>Hi</b>')
  expect(cleanHtml('<a href="javascript:alert(1)">bad</a> <a href=\'https://a.example/?a=1&amp;b="2"\' target=_blank>good</a>')).toBe('bad <a href="https://a.example/?a=1&amp;b=&quot;2&quot;">good</a>')
  expect(cleanHtml('<style>p{}</style><STRONG>a</STRONG> &lt;b&gt; <span style="x">c</span>')).toBe('<b>a</b> &lt;b&gt; c')
  expect(cleanHtml('<b>open <i>end')).toBe('<b>open <i>end</i></b>')
})

test('any text becomes safe and stays the same when cleaned again', () => {
  fc.assert(
    fc.property(fc.array(fc.constantFrom('<b>', '</b>', '<a href="', 'javascript:', 'https://a.b', '">', '<', '>', '&lt;', '&', '"', "'", 'x', '<script>', '</script>', '<!--', '-->', '<li>', '</ul>', '&#60;', 'onload=')), (parts) => {
      const once = cleanHtml(parts.join(''))
      expect(cleanHtml(once)).toBe(once)
      expect(once).toMatch(/^(?:[^<>]|<\/?(?:b|i|u|s|ul|ol|li|p|a)>|<br>|<a href="https?:\/\/[^"<>]*">)*$/)
    }),
  )
})

test('lists and lines read well as plain text', () => {
  expect(plainOf('<p>Agenda</p><ul><li>Budget</li><li>Plans</li></ul>Then<br>lunch')).toBe('Agenda\n• Budget\n• Plans\nThen\nlunch')
  expect(plainOf('<ol><li>One</li><li>Two</li></ol>')).toBe('1. One\n2. Two')
  expect(plainOf(htmlOfPlain('a < b\n\nc & d'))).toBe('a < b\n\nc & d')
})

test('formatting that no longer fits the text is dropped', () => {
  expect(richOf({ description: 'Agenda', richDescription: '<b>Agenda</b>' })).toBe('<b>Agenda</b>')
  expect(richOf({ description: 'Rewritten', richDescription: '<b>Agenda</b>' })).toBeNull()
  expect(richOf({ description: 'From <b>elsewhere</b>', richDescription: null })).toBe('From <b>elsewhere</b>')
  expect(richOf({ description: 'a < b', richDescription: null })).toBeNull()
  expect(isFormatted('one<br>two')).toBe(false)
})
