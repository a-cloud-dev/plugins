import { ChangeSet } from '@codemirror/state'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { Room } from '../core/room.ts'
import { Shared } from '../core/shared.ts'
import { Cloud } from './cloud.ts'

const START = 'the old quay'
const STATE = JSON.stringify({ files: { a: START } })
const PASTE = '\\section{Quay} “ä” 12345\n'.repeat(5000)

beforeEach(() => void vi.useFakeTimers())
afterEach(() => void vi.useRealTimers())

async function writing(most?: number) {
  const cloud = new Cloud(STATE, most)
  const room = new Room(cloud, { onArrived: () => undefined, onState: () => undefined, onPeople: () => undefined, onSettled: () => undefined, onClosed: () => undefined })
  await room.join('1')
  const type = (words: string) => {
    const length = room.text('a')?.length ?? 0
    room.edit('a', ChangeSet.of({ from: length, insert: words }, length))
  }
  const kept = () => {
    const later = new Shared()
    later.start(0, STATE)
    for (const operation of cloud.log) later.receive(operation)
    return String(later.text('a'))
  }
  return { cloud, room, type, kept }
}

test('closing at any moment of a large paste keeps every word or asks before', async () => {
  let [asked, whole] = [0, 0]
  for (let after = 0; after < 9000; after += 170) {
    const { cloud, room, type, kept } = await writing()
    type(PASTE)
    await vi.advanceTimersByTimeAsync(after)
    const isAsking = room.state.isLosing || cloud.asks
    cloud.close()
    const isWhole = kept() === START + PASTE
    expect(isAsking || isWhole).toBe(true)
    asked += Number(isAsking)
    whole += Number(isWhole)
    vi.clearAllTimers()
  }
  expect(asked).toBeGreaterThan(5)
  expect(whole).toBeGreaterThan(5)
})

test('closing after a few letters asks nothing and loses nothing', async () => {
  for (let after = 160; after < 1500; after += 60) {
    const { cloud, room, type, kept } = await writing()
    type(' one')
    await vi.advanceTimersByTimeAsync(after)
    type(' two')
    await vi.advanceTimersByTimeAsync(160)
    expect(room.state.isLosing || cloud.asks).toBe(false)
    cloud.close()
    expect(kept()).toBe(`${START} one two`)
    vi.clearAllTimers()
  }
})

test('what the room refuses is sent smaller, and until then closing asks', async () => {
  const { cloud, room, type, kept } = await writing(20_000)
  type(PASTE)
  await vi.advanceTimersByTimeAsync(1000)
  expect(cloud.refusals.length).toBeGreaterThan(0)
  expect(room.state.isLosing).toBe(true)
  await vi.advanceTimersByTimeAsync(120_000)
  expect(kept()).toBe(START + PASTE)
  expect(room.state.isLosing).toBe(false)
})

test('a change too long for the room is put back and the next one still goes in', async () => {
  const { room, kept } = await writing()
  const insert = (words: string) => () => ChangeSet.of({ from: 0, insert: words }, room.text('a')?.length ?? 0)
  const long = room.decide({ id: '1', isIn: true, file: 'a', find: insert('x'.repeat(90_000)) })
  const short = room.decide({ id: '2', isIn: true, file: 'a', find: insert('Here: ') })
  await vi.advanceTimersByTimeAsync(10_000)
  expect([await long, await short]).toEqual(['long', 'done'])
  expect(kept()).toBe(`Here: ${START}`)
})

test('closing after letters of somebody else keeps the words of both and breaks nothing', async () => {
  const other = JSON.stringify({ f: 'a', c: ChangeSet.of({ from: 0, insert: 'Look: ' }, START.length).toJSON() })
  for (let after = 160; after < 1500; after += 60) {
    const { cloud, room, type, kept } = await writing()
    await vi.advanceTimersByTimeAsync(1000)
    type(' one')
    await vi.advanceTimersByTimeAsync(Math.min(after, 390))
    cloud.heard(other)
    await vi.advanceTimersByTimeAsync(Math.max(0, after - 390))
    expect(room.state.isLosing || cloud.asks).toBe(false)
    cloud.close()
    expect(kept()).toBe(`Look: ${START} one`)
    vi.clearAllTimers()
  }
})

test('a change that fits no text is left out by everybody', () => {
  const shared = new Shared()
  shared.start(0, STATE)
  const change = (length: number) => JSON.stringify({ f: 'a', c: ChangeSet.of({ from: 0, insert: 'x' }, length).toJSON() })
  for (const data of [change(3), JSON.stringify({ f: 'a', c: 'broken' })]) expect(shared.receive({ batch: 'late', data })).toBeNull()
  shared.receive({ batch: 'good', data: change(START.length) })
  expect(String(shared.text('a'))).toBe(`x${START}`)
})

test('a state the cloud holds already is kept, not refused', async () => {
  const { cloud, room, type } = await writing()
  type(' one')
  await vi.advanceTimersByTimeAsync(20_000)
  const before = cloud.tries
  await room.still()
  await vi.advanceTimersByTimeAsync(20_000)
  expect(cloud.tries).toBe(before + 1)
  expect(room.state.isOffline).toBe(false)
})
