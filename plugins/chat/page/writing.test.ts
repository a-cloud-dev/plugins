import { expect, test } from 'vitest'
import { tokensOf } from '../surface/talk/coloured.ts'
import { hasMarks, partsOf } from '../surface/talk/markup.ts'
import { draftBeside, keep, newest, writtenIn, type Drafts } from './shared/drafts.ts'
import { draftOf, draftParts, withSubject } from './shared/feed.ts'
import { listingOf } from './shared/languages.ts'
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

test('code is coloured for its language and never loses a letter', () => {
  const told = (text: string) => {
    const { family, code } = listingOf(text)
    const tokens = tokensOf(code, family)
    expect(tokens.map((token) => token.text).join('')).toBe(code)
    return tokens.filter((token) => token.kind !== 'plain').map((token) => `${token.kind}:${token.text}`)
  }
  expect(told('rust\nlet high = 4; // tide')).toEqual(['word:let', 'number:4', 'note:// tide'])
  expect(told('def tide(day):\n    return "high" # noon')).toEqual(['word:def', 'word:return', 'text:"high"', 'note:# noon'])
  expect(told("SELECT name FROM boats WHERE berth = 3")).toEqual(['word:SELECT', 'word:FROM', 'word:WHERE', 'number:3'])
  expect(told('<b class="x">Pier</b>')).toEqual(['word:<b', 'text:"x"', 'word:>', 'word:</b', 'word:>'])
  expect(told('Low water at 6, high water for all')).toEqual([])
  expect(told('js\nconst open = "never closed')).toEqual(['word:const'])
})

test('the language of a code is no word of the message', () => {
  expect(listingOf('hello\nworld')).toEqual({ language: '', family: null, code: 'hello\nworld' })
  expect(plainOf('See ```\nsql\nselect 1\n``` please')).toBe('See select 1 please')
  expect(plainOf('Try: ``` rust fn low(day: u32) { ... ')).toBe('Try: fn low(day: u32) { ...')
  expect(plainOf('See ```go there``` please')).toBe('See go there please')
  expect(plainOf('See ```hello``` please')).toBe('See hello please')
})

test('a page drawn before does not bring an older draft back, a page drawn later is right', () => {
  const [first, later] = ['2026-12-25T06:00:00.100Z', '2026-12-25T06:00:00.200Z']
  const drafts: Drafts = new Map()
  const harbour = writtenIn('harbour', null)
  expect(newest(drafts, harbour, 'one', first)).toBe('one')
  keep(drafts, harbour, 'one two', first)
  expect(newest(drafts, harbour, 'one', first)).toBe('one two')
  expect(newest(drafts, writtenIn('harbour', 'root'), 'answer', first)).toBe('answer')
  expect(newest(drafts, harbour, 'from the phone', later)).toBe('from the phone')
  keep(drafts, harbour, '', later)
  expect(newest(drafts, harbour, 'from the phone', later)).toBe('')
})

test('words that wait to be sent again do not stand in the writing line as well', () => {
  expect(draftBeside('Hello :smile: ', [{ text: 'Hello 😄' }])).toBe('')
  expect(draftBeside('Something else', [{ text: 'Hello' }])).toBe('Something else')
})
