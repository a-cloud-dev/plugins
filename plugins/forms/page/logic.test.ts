import { expect, test } from 'vitest'
import answers from '../tests/answers.json' with { type: 'json' }
import changes from '../tests/changes.json' with { type: 'json' }
import flows from '../tests/flow.json' with { type: 'json' }
import { filledIn, walk } from './ask/flow.ts'
import type { Values } from './ask/value.ts'
import { numberOf, wrongWith } from './ask/value.ts'
import { arrived, edited, opened, redone, undone } from './edit/paper.ts'
import { apply, diff, isNothing, type Doc } from './shared/change.ts'
import { BLANK, KINDS, type Item } from './shared/types.ts'

type Loose = { id?: string; kind?: string; options?: object[]; rows?: object[]; check?: object; when?: object }

const kindOf = (name = 'short') => KINDS.find((kind) => kind === name) ?? 'short'

const itemOf = ({ kind, options = [], rows = [], check = {}, when = {}, ...rest }: Loose): Item => ({
  ...BLANK,
  id: 'q',
  ...rest,
  kind: kindOf(kind),
  options: options.map((option) => ({ id: '', text: '', places: null, goto: '', ...option })),
  rows: rows.map((row) => ({ id: '', text: '', ...row })),
  check: { ...BLANK.check, ...check },
  when: { ...BLANK.when, ...when },
})

const head = { title: '', intro: '', colour: '', picture: null, position: 50, logo: null }
const short = (word: string): Item => ({ ...BLANK, id: word.split(':')[0] ?? '', title: word })
const docOf = (words: string[]): Doc => ({ head, items: words.map(short) })
const wordsOf = ({ items }: Doc) => items.map(({ title }) => title)
const valuesOf = (values: object): Values => Object.fromEntries(Object.entries(values))

test.each(changes.map((one) => [one.name, one]))('change: %s', (_, one) => {
  const change = { head: null, put: (one.put ?? []).map(short), gone: one.gone ?? [], order: one.order ?? null }
  expect(wordsOf(apply(docOf(one.before), change))).toEqual(one.after)
})

test.each(flows.map((one) => [one.name, one]))('flow: %s', (_, one) => {
  const items = one.items.map(itemOf)
  const values = valuesOf(one.values)
  expect(walk(items, values).map((part) => part.items.map(({ id }) => id))).toEqual(one.pages)
  if (one.text !== undefined) expect(filledIn(one.text, items, values)).toBe(one.filled)
})

test.each(answers.map((one) => [JSON.stringify(one), one]))('answer: %s', (_, one) => {
  expect(wrongWith(itemOf(one.item), one.value)).toBe(one.wrong)
})

test('a number is read the way the language writes it', () => {
  expect([numberOf('1.234,5', 'de'), numberOf('1,234.5', 'en')]).toEqual(['1234.5', '1234.5'])
})

test('undo and redo keep what somebody else changed meanwhile', () => {
  const start = opened({ rev: 1, head, items: docOf(['a:1', 'b:1']).items })
  const mine = edited(start, docOf(['a:2', 'b:1']))
  const theirs = arrived(mine, { rev: 2, head, items: docOf(['a:1', 'b:9']).items })
  expect(wordsOf(theirs.doc)).toEqual(['a:2', 'b:9'])
  expect(wordsOf(undone(theirs).doc)).toEqual(['a:1', 'b:9'])
  expect(wordsOf(redone(undone(theirs)).doc)).toEqual(['a:2', 'b:9'])
})

test('typing in one field is one step back', () => {
  const start = opened({ rev: 1, head, items: docOf(['a:1']).items })
  const typed = edited(edited(start, docOf(['a:2']), 'a.title'), docOf(['a:3']), 'a.title')
  expect(wordsOf(undone(typed).doc)).toEqual(['a:1'])
})

test('what is the same needs no saving', () => {
  expect(isNothing(diff(docOf(['a:1']), docOf(['a:1'])))).toBe(true)
})
