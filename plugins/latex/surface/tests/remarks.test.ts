import { EditorState, Text } from '@codemirror/state'
import { expect, test } from 'vitest'
import { placeOf, remarksIn, threadsOf } from '../core/remarks.ts'
import { marked, markedAt, setRemarks } from '../editor/marked.ts'
import { othersIn } from '../editor/others.ts'

const raw = { id: '1', entry: '7', parent: null, kind: 'comment', author: 'user:2', name: 'Ben', body: 'Which?', put: '', quote: 'quay', from: 8, to: 12, state: 'open', created_at: '' }

test('answers stand under their first remark', () => {
  const threads = threadsOf(remarksIn([raw, { ...raw, id: '2', parent: '1', body: 'This' }, null]))
  expect(threads).toHaveLength(1)
  expect(threads[0]?.answers.map(({ body }) => body)).toEqual(['This'])
})

test('a remark is found by its words when the place has moved', () => {
  expect(placeOf(Text.of(['The old quay']), raw)).toEqual({ from: 8, to: 12 })
  expect(placeOf(Text.of(['quay, and then the old quay']), raw)).toEqual({ from: 0, to: 4 })
  expect(placeOf(Text.of(['Nothing left']), raw)).toBeNull()
})

test('a mark goes with the words around it', () => {
  let state = EditorState.create({ doc: 'The old quay', extensions: marked(() => undefined) })
  state = state.update({ effects: setRemarks.of(remarksIn([raw])) }).state
  state = state.update({ changes: { from: 0, insert: 'Look: ' } }).state
  state = state.update({ effects: setRemarks.of(remarksIn([raw])) }).state
  expect(markedAt(state, '1')).toMatchObject({ from: 14, to: 18 })
  state = state.update({ effects: setRemarks.of([]) }).state
  expect(markedAt(state, '1')).toBeUndefined()
})

test('a place of somebody else is read only in the known form', () => {
  const [good, bad] = othersIn([{ member: 'a', person: '2', name: 'Ben', state: '{"file":"7","from":3,"to":5}' }, { member: 'b', person: '3', name: 'Cy', state: 'no' }])
  expect(good).toMatchObject({ file: '7', from: 3, to: 5 })
  expect(bad).toMatchObject({ file: '', from: 0, to: 0 })
})
