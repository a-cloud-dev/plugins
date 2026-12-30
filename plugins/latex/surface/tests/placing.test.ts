import { ChangeSet, Text } from '@codemirror/state'
import { expect, test } from 'vitest'
import { Places } from '../core/places.ts'

const remark = (from: number, to: number) => ({ id: '1', entry: 'a', parent: null, kind: 'change' as const, author: '1', name: 'Ada', body: '', put: 'new', quote: 'old', from, to, state: '', at: '' })

test('a place that was not sure is looked at again when the server knows better', () => {
  const doc = Text.of(['old quay, old ship'])
  const places = new Places()
  expect(places.sure(remark(5, 8), doc)).toBeNull()
  expect(places.sure(remark(5, 8), doc)).toBeNull()
  expect(places.sure(remark(10, 13), doc)).toEqual({ from: 10, to: 13 })
})

test('a place that is sure stays with its words, whatever comes late', () => {
  const doc = Text.of(['old quay, old ship'])
  const places = new Places()
  expect(places.sure(remark(10, 13), doc)).toEqual({ from: 10, to: 13 })
  const changes = ChangeSet.of({ from: 0, insert: 'the ' }, doc.length)
  places.moved('a', changes)
  expect(places.sure(remark(0, 3), changes.apply(doc))).toEqual({ from: 14, to: 17 })
})
