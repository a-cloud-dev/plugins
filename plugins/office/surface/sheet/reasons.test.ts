import { expect, test } from 'vitest'
import { because, culprit, type Reason } from './reasons.ts'

const german = (reason: Reason) => because(reason)[1]

test('an error is told in one sentence with the cell to blame', () => {
  const text: Reason = { error: '#WERT!', at: null, why: { kind: 'text', at: 'B7', text: '12 €' } }
  expect(german(text)).toBe('In B7 steht „12 €“. Das ist Text, keine Zahl.')
  expect(culprit(text)).toBe('B7')
  expect(culprit({ ...text, at: 'C3' })).toBe('C3')
  expect(german({ error: '#DIV/0!', at: null, why: { kind: 'zero', at: null, empty: false, part: 'A1-A2' } })).toBe('A1-A2 ergibt 0, und durch 0 lässt sich nicht teilen.')
})

test('a lookup without a hit names what is nearly the same', () => {
  const lost: Reason = { error: '#NV', at: null, why: { kind: 'missing', what: '4711', from: 'D1', in: 'A1:A9', near: { at: 'A3', how: 'text' } } }
  expect(german(lost)).toBe('„4711“ kommt in A1:A9 nicht vor. In A3 steht es, aber als Text.')
  expect(culprit(lost)).toBe('A3')
  expect(german({ error: '#NV', at: null, why: { kind: 'missing', what: '', from: 'D1', in: 'A1:A9' } })).toBe('D1, die gesuchte Zelle, ist leer.')
})

test('what nobody knows more about still says what the error means', () => {
  expect(german({ error: '#ZAHL!', at: null, why: { kind: 'other', function: 'WURZEL' } })).toMatch(/^Diese Zahl gibt es nicht/)
  expect(german({ error: '#WERT!', at: null, why: { kind: 'other', function: 'LINKS' } })).toBe('LINKS kann mit diesen Werten nicht rechnen.')
})
