import { expect, test } from 'vitest'
import { choicesOf, doingOf, notifyOf, shelvesOf, starOf, type Placed } from './more.ts'

const placed: Placed = { room: 'r1', starred: false, notify: 'mentions', shelf: 4, shelves: [{ id: 4, name: 'Harbour' }, { id: 5, name: 'Boats' }], isChannel: false }
const say = (key: string) => key

test('a chat moves only into sections it is not in, and out of its own', () => {
  expect(shelvesOf(placed, say).map((one) => one.id)).toEqual(['into:5', 'out'])
  expect(shelvesOf({ ...placed, shelf: null }, say).map((one) => one.id)).toEqual(['into:4', 'into:5'])
})

test('a channel has no sections to move into', () => {
  expect(shelvesOf({ ...placed, isChannel: true, shelf: null }, say)).toEqual([])
})

test('the present choice of notices is ticked', () => {
  expect(notifyOf(placed, say).filter((one) => one.checked).map((one) => one.id)).toEqual(['notify:mentions'])
})

test('every entry leads to what it says', () => {
  expect(starOf(placed, say).label).toBe('star.do')
  expect(doingOf('star', placed)).toEqual({ path: '/c/r1/place', input: { starred: true } })
  expect(doingOf('into:5', placed)).toEqual({ path: '/c/r1/place', input: { shelf: 5, moved: true } })
  expect(doingOf('out', placed)).toEqual({ path: '/c/r1/place', input: { shelf: null, moved: true } })
  expect(doingOf('notify:nothing', placed)).toEqual({ path: '/c/r1/notify', input: { notify: 'nothing' }, done: 'notify.nothing' })
  expect(doingOf('pins', placed)).toBeNull()
})

test('the section of a chat is one choice, and none is one of them', () => {
  expect(choicesOf(placed, say)).toEqual({ value: 'into:4', options: [{ value: 'out', label: 'shelf.none' }, { value: 'into:4', label: 'Harbour' }, { value: 'into:5', label: 'Boats' }] })
  expect(choicesOf({ ...placed, shelf: null }, say).value).toBe('out')
})
