import { ChangeSet, Text } from '@codemirror/state'
import { expect, test } from 'vitest'
import { hunksOf, proposalOf, rebased, totalOf, wideHunks, type Proposal } from '../core/hunks.ts'

const doc = (words: string): Text => Text.of(words.split('\n'))
const typed = ({ base, total }: Proposal, from: number, to: number, insert: string): Proposal => ({ base, total: total.compose(ChangeSet.of({ from, to, insert }, total.newLength)) })
const shown = ({ base, total }: Proposal): string => total.apply(base).toString()

test('typing becomes one change for each passage', () => {
  let one = proposalOf(doc('the old quay is closed'), [])
  one = typed(one, 4, 7, 'n')
  one = typed(one, 5, 5, 'ew')
  one = typed(one, 12, 12, ' today')
  expect(shown(one)).toBe('the new quay today is closed')
  expect(wideHunks(one).map(({ wide }) => [wide.quote, wide.put])).toEqual([['old', 'new'], ['quay', 'quay today']])
})

test('what is typed and taken back is no change', () => {
  const one = typed(typed(proposalOf(doc('quay'), []), 0, 1, ''), 0, 0, 'q')
  expect(hunksOf(one)).toEqual([])
})

test('words of others move the own changes', () => {
  const one = typed(proposalOf(doc('the old quay'), []), 4, 7, 'new')
  const { proposal, view } = rebased(one, ChangeSet.of({ from: 0, insert: 'See ' }, 12), [])
  expect(shown(proposal)).toBe('See the new quay')
  expect(view.apply(doc(shown(one))).toString()).toBe('See the new quay')
})

test('an accepted change stands once, the others stay open', () => {
  let one = proposalOf(doc('the old quay is closed'), [])
  one = typed(one, 12, 12, ' today')
  one = typed(one, 4, 7, 'new')
  const [, second] = wideHunks(one)
  const accepted = totalOf(one.base, [second!.wide])
  const { proposal, view } = rebased(one, accepted, [second!.hunk])
  expect(proposal.base.toString()).toBe('the old quay today is closed')
  expect(shown(proposal)).toBe('the new quay today is closed')
  expect(view.apply(doc(shown(one))).toString()).toBe(shown(proposal))
  expect(hunksOf(proposal)).toEqual([{ from: 4, to: 7, put: 'new' }])
})

test('a refused change leaves the text', () => {
  const one = typed(proposalOf(doc('the old quay'), []), 4, 7, 'new')
  const { proposal, view } = rebased(one, ChangeSet.empty(12), hunksOf(one))
  expect(shown(proposal)).toBe('the old quay')
  expect(view.apply(doc(shown(one))).toString()).toBe('the old quay')
})

test('an open suggestion comes back as it was typed', () => {
  const one = typed(proposalOf(doc('a quay\n\nend'), []), 6, 6, '\nnew line')
  const again = proposalOf(one.base, wideHunks(one).map(({ wide }) => wide))
  expect(shown(again)).toBe(shown(one))
})

test('a suggestion takes whole words', () => {
  let one = proposalOf(doc('we count two ships'), [])
  one = typed(one, 10, 12, 'hree')
  one = typed(one, 4, 5, 'a')
  one = typed(one, 7, 7, 's')
  expect(shown(one)).toBe('we caunst three ships')
  expect(wideHunks(one).map(({ wide }) => [wide.quote, wide.put])).toEqual([['count', 'caunst'], ['two', 'three']])
  expect(shown({ base: one.base, total: totalOf(one.base, hunksOf(one)) })).toBe(shown(one))
})
