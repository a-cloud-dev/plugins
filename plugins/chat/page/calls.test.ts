import { expect, test } from 'vitest'
import { guardedCall, sealedCall } from '../surface/sealed/calls.ts'
import { remembers } from '../surface/sealed/remembering.ts'
import type { SurfaceStore } from '../surface/sealed/shelf.ts'
import { NOTHING, type Answer } from '../surface/talk/link.ts'

function onDevice(): SurfaceStore {
  const held = new Map<string, Uint8Array>()
  return {
    get: async (names) => [...names].map((name) => held.get(name)),
    keys: async (prefix = '') => [...held.keys()].filter((name) => name.startsWith(prefix)),
    change: async ({ put = {}, delete: gone = [] }) => {
      for (const [name, value] of put instanceof Map ? put : Object.entries(put)) held.set(name, value)
      for (const name of gone) held.delete(name)
    },
    lock: async (_, work) => work(),
    clear: async () => held.clear(),
    beforeSignOut: async () => undefined,
  }
}

function overWire() {
  const sent: string[] = []
  const call = async (path: string): Promise<Answer> => {
    sent.push(path)
    return { ok: true, value: null, reason: '' }
  }
  return { sent, call }
}

const t = (key: string) => key

test('no path with words leaves an encrypted chat without its keys', async () => {
  const { sent, call } = overWire()
  const data = { ...NOTHING, room: 'r1', encrypted: true }
  const sealed = sealedCall({ call, desk: null, store: onDevice(), data, hall: null, t })
  for (const does of ['say', 'edit', 'draft', 'spread', 'poll', 'forward', 'remind']) expect((await sealed(`/c/r1/${does}`, { text: 'words' })).ok).toBe(false)
  expect((await sealed('/reminders', { text: 'words' })).ok).toBe(false)
  expect(sent).toEqual([])
  await sealed('/c/r1/react', { event: 'e' })
  expect(sent).toEqual(['/c/r1/react'])
})

test('a chat that was encrypted takes no open words when the server says it is not', async () => {
  const { sent, call } = overWire()
  const store = onDevice()
  await remembers(store, '!r1:cloud.example.org')
  expect((await guardedCall(call, store, 'r1', t)('/c/r1/say', { text: 'words' })).ok).toBe(false)
  expect(sent).toEqual([])
  expect((await guardedCall(call, store, 'r2', t)('/c/r2/say', { text: 'words' })).ok).toBe(true)
})
