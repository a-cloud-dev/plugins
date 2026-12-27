import { expect, test, vi } from 'vitest'
import { choose } from './cardMenu.ts'

const actions = () => ({ answerAgain: vi.fn(), edit: vi.fn(), remove: vi.fn(), duplicate: vi.fn(), forward: vi.fn(), write: vi.fn() })

test.each([['edit', 'edit'], ['delete', 'remove'], ['forward', 'forward'], ['write', 'write']] as const)('"%s" of the menu does only that', (id, name) => {
  const doings = actions()
  choose(id, doings)
  expect(Object.entries(doings).filter(([, doing]) => doing.mock.calls.length > 0).map(([called]) => called)).toEqual([name])
})

test('a copy goes to the calendar that was chosen', () => {
  const doings = actions()
  choose('copy:workshop', doings)
  expect(doings.duplicate).toHaveBeenCalledExactlyOnceWith('workshop')
  expect(doings.edit).not.toHaveBeenCalled()
})

test('an invitation is answered from the menu', () => {
  const doings = actions()
  choose('answer:declined', doings)
  expect(doings.answerAgain).toHaveBeenCalledExactlyOnceWith('declined')
})
