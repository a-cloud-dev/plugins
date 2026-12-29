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
  for (const isPair of [true, false]) {
    const { sent, call } = overWire()
    const guarded = guardedCall(call, new Gate(new Memory(store)), () => isPair, t)
    for (const does of DOES) expect((await guarded(`/c/r1/${does}`, { text: 'words' })).ok).toBe(false)
    expect((await guarded('/c/r2/spread', { events: [], to: 'r1' })).ok).toBe(false)
    expect((await guarded('/c/r2/forward', { events: [], to: ['r3', 'r1'] })).ok).toBe(false)
    expect(sent).toEqual([])
    expect((await guarded('/c/r2/say', { text: 'words' })).ok).toBe(true)
  }
})

test('a store that cannot be read is no proof of an open chat', async () => {
  const store = Object.assign(onDevice(), { why: 'unavailable' })
  const gate = new Gate(new Memory(store))
  expect(await gate.lets('r1', true)).toBe(false)
  expect(await gate.lets('r1', false)).toBe(true)
  gate.waves()
  expect(await gate.lets('r1', true)).toBe(true)
})

test('what was seen as encrypted stays closed, also if the store fails then or later', async () => {
  const store = Object.assign(onDevice(), { why: 'unavailable' })
  const gate = new Gate(new Memory(store))
  await gate.saw('r1')
  gate.waves()
  expect(await gate.lets('r1', true)).toBe(false)
  store.why = ''
  await gate.reads()
  store.why = 'ended'
  expect([await gate.lets('r1', false), await gate.lets('r2', true)]).toEqual([false, true])
  store.why = ''
  expect(await new Memory(store).sealedRooms()).toEqual(['r1'])
})
