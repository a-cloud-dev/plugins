import { expect, test, vi } from 'vitest'
import { choose } from './cardMenu.ts'
import { hexOf } from './colours.ts'

const actions = () => ({ answerAgain: vi.fn(), edit: vi.fn(), remove: vi.fn(), duplicate: vi.fn(), forward: vi.fn(), write: vi.fn(), color: vi.fn() })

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

test('the colour of the event is chosen in the menu, also the one of its calendar', () => {
  const doings = actions()
  choose('colour:red', doings)
  choose('colour:calendar', doings)
  expect(doings.color.mock.calls).toEqual([[hexOf('red')], [null]])
})
