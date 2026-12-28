import { expect, test } from 'vitest'
import { keepWaiting, metIn, peoplePath, waiting } from './shared/beginning.ts'

const ben = { id: 'ben', name: 'Ben' }
const cleo = { id: 'cleo/ä', name: 'Cleo' }

test('the address names the chosen people', () => {
  expect(peoplePath([])).toBe('/people')
  expect(peoplePath([ben, cleo])).toBe('/people?with=ben,cleo%2F%C3%A4')
})

test('words left behind wait for the next new message', () => {
  keepWaiting('Who has the ladder? ')
  expect(waiting()).toBe('Who has the ladder?')
  keepWaiting('')
  expect(waiting()).toBe('')
})

test('nothing is sent on before the server has answered for exactly these people', () => {
  const data = { frame: {}, to: [ben], met: null }
  const known = Reflect.apply(metIn, null, [data, [ben], ''])
  expect(known).toEqual({ isKnown: true, talk: null })
  expect(Reflect.apply(metIn, null, [data, [ben, cleo], '']).isKnown).toBe(false)
})

test('a name begins another group, a pair keeps its chat', () => {
  const met = { room: { id: 'r' }, head: {}, messages: [], older: null }
  const group = { frame: {}, to: [ben, cleo], met }
  expect(Reflect.apply(metIn, null, [group, [cleo, ben], '']).talk.room.id).toBe('r')
  expect(Reflect.apply(metIn, null, [group, [ben, cleo], 'Night']).talk).toBeNull()
  expect(Reflect.apply(metIn, null, [{ ...group, to: [ben] }, [ben], 'Night']).talk.room.id).toBe('r')
})
