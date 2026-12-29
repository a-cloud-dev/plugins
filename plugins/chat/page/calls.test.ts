import { expect, test } from 'vitest'
import { guardedCall, sealedCall } from '../surface/sealed/calls.ts'
import { Gate } from '../surface/sealed/gate.ts'
import { Memory } from '../surface/sealed/memory.ts'
import { NOTHING, type Answer } from '../surface/talk/link.ts'
import { onDevice } from './testing/device.ts'

function overWire() {
  const sent: string[] = []
  const call = async (path: string): Promise<Answer> => {
    sent.push(path)
    return { ok: true, value: null, reason: '' }
  }
  return { sent, call }
}

const t = (key: string) => key
const DOES = ['say', 'draft', 'edit', 'spread', 'poll', 'forward', 'remind']

test('no path with words leaves an encrypted chat without its keys', async () => {
  const { sent, call } = overWire()
  const data = { ...NOTHING, room: 'r1', encrypted: true }
  const sealed = sealedCall({ call, desk: null, store: onDevice(), data, hall: null, t })
  for (const does of DOES) expect((await sealed(`/c/r1/${does}`, { text: 'words' })).ok).toBe(false)
  expect((await sealed('/reminders', { text: 'words' })).ok).toBe(false)
  expect(sent).toEqual([])
  await sealed('/c/r1/react', { event: 'e' })
  expect(sent).toEqual(['/c/r1/react'])
})

test('a chat that was encrypted takes no open words, whatever the server calls it now', async () => {
  const store = onDevice()
  await new Gate(new Memory(store)).saw('r1')
  const { sent, call } = overWire()
  const guarded = guardedCall(call, new Gate(new Memory(store)), t)
  for (const does of DOES) expect((await guarded(`/c/r1/${does}`, { text: 'words' })).ok).toBe(false)
  expect((await guarded('/c/r2/spread', { events: [], to: 'r1' })).ok).toBe(false)
  expect((await guarded('/c/r2/forward', { events: [], to: ['r3', 'r1'] })).ok).toBe(false)
  expect(sent).toEqual([])
  expect((await guarded('/c/r2/say', { text: 'words' })).ok).toBe(true)
})

test('a store that cannot be read is no proof of an open chat', async () => {
  const store = Object.assign(onDevice(), { why: 'unavailable' })
  const gate = new Gate(new Memory(store))
  expect(await gate.lets('r1')).toBe(false)
  gate.waves('r1')
  expect([await gate.lets('r1'), await gate.lets('r2')]).toEqual([true, false])
})

test('who never had an encrypted chat is never asked about one', async () => {
  const told: unknown[] = []
  const gate = new Gate(new Memory(Object.assign(onDevice(), { why: 'unavailable' })), (rooms) => told.push(rooms), false)
  await gate.reads()
  expect([await gate.lets('r1'), gate.verdict('r1')]).toEqual([true, 'open'])
  expect(told.at(-1)).toEqual([])
})

test('the page hears which chats are closed only when that is known', async () => {
  const told: unknown[] = []
  const store = Object.assign(onDevice(), { why: 'unavailable' })
  const gate = new Gate(new Memory(store), (rooms) => told.push(rooms))
  await gate.reads()
  expect(told).toEqual([null])
  store.why = ''
  await gate.saw('r1')
  expect(told.at(-1)).toEqual(['r1'])
})

test('what was seen as encrypted stays closed, also if the store fails then or later', async () => {
  const store = Object.assign(onDevice(), { why: 'unavailable' })
  const gate = new Gate(new Memory(store))
  await gate.saw('r1')
  gate.waves('r1')
  expect(await gate.lets('r1')).toBe(false)
  store.why = ''
  await gate.reads()
  store.why = 'ended'
  expect([await gate.lets('r1'), await gate.lets('r2')]).toEqual([false, true])
  store.why = ''
  expect(await new Memory(store).sealedRooms()).toEqual(['r1'])
})
