import { expect, test } from 'vitest'
import { hasMarks, partsOf } from '../surface/talk/markup.ts'
import { draftOf, draftParts, withSubject } from './shared/feed.ts'
import { plainOf } from './shared/plain.ts'

const bold = (text: string) => ({ kind: 'styled', style: 'bold', parts: [{ kind: 'text', text }] })

test('two stars are bold as one star is, and leave no star standing', () => {
  expect(partsOf('**Tides**', [])).toEqual([bold('Tides')])
  expect(partsOf('*Tides*', [])).toEqual([bold('Tides')])
  expect(partsOf('see **high tide**, *low tide*', [])).toEqual([{ kind: 'text', text: 'see ' }, bold('high tide'), { kind: 'text', text: ', ' }, bold('low tide')])
  expect(partsOf('**a** and **b**', []).filter((part) => part.kind === 'styled')).toEqual([bold('a'), bold('b')])
  expect(partsOf('***both***', [])).toEqual([{ kind: 'styled', style: 'bold', parts: [bold('both')] }])
  expect(partsOf('~~gone~~', [])).toEqual([{ kind: 'styled', style: 'strike', parts: [{ kind: 'text', text: 'gone' }] }])
  expect(plainOf('**Tides** at six')).toBe('Tides at six')
})

test('stars that mean no style stay as they are', () => {
  for (const text of ['2**3**4', '** a **', '****', '**open', 'a*b*c', 'a * b * c']) expect(hasMarks(text)).toBe(false)
  expect(['**a**', '- one', '> said', '`x`'].map(hasMarks)).toEqual([true, true, true, true])
})

test('a draft of a post holds its subject, also without a word below it', () => {
  expect(draftParts(draftOf('Tides', ''))).toEqual({ subject: 'Tides', rest: '' })
  expect(draftParts(draftOf(' High *tide* ', 'at six'))).toEqual({ subject: 'High tide', rest: 'at six' })
  expect(draftParts(draftOf('', 'only *words*'))).toEqual({ subject: '', rest: 'only *words*' })
  expect(draftOf('Tides', 'at six')).toBe(withSubject('Tides', 'at six'))
  expect(draftOf('  ', '')).toBe('')
})
