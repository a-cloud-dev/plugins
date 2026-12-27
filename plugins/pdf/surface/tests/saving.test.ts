import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { Saving } from '../core/saving.ts'

type Heard = { type: string; data: unknown }

function started(answers: string | string[], download: () => Promise<void> = async () => undefined, took = 1, size = 1, kept = 0) {
  const sent: Heard[] = []
  const waiting = [answers].flat()
  let hear: (message: Heard) => void = () => undefined
  const surface = {
    send: (type: string, data: unknown = null) => {
      sent.push({ type, data })
      if (type === 'save') setTimeout(() => hear({ type: 'saved', data: { outcome: waiting.length > 1 ? waiting.shift() : waiting[0], version: 'v2' } }), took)
    },
    download,
    upload: async (name: string) => `up-${name}`,
    onMessage: (listener: typeof hear) => ((hear = listener), () => undefined),
  }
  const done = vi.fn()
  const content = vi.fn(async (whole: boolean) => ({ bytes: new Uint8Array(whole ? size : size - kept), kept: whole ? 0 : kept }))
  const newer = vi.fn(async () => Array.isArray(answers))
  const saving = new Saving(surface as never, { name: 'Trip.pdf', settled: async () => undefined, content, version: () => 'v1', kept: done, newer }, true)
  return { sent, saving, kept: done, newer, content }
}

beforeEach(() => void vi.useFakeTimers())
afterEach(() => void vi.useRealTimers())

test('a change is saved by itself after a rest', async () => {
  const { sent, saving, kept } = started('saved')
  saving.changed()
  expect(saving.store.get().state).toBe('changed')

  await vi.advanceTimersByTimeAsync(1600)

  expect(sent).toEqual([{ type: 'save', data: { uploads: ['up-Trip.pdf'], version: 'v1', kept: null } }])
  expect([saving.store.get().state, kept.mock.calls]).toEqual(['saved', [['v2']]])
})

test.each(['conflict', 'refused'])('after the answer "%s" nothing is written any more, but a copy can be kept', async (outcome) => {
  const { sent, saving, kept } = started(outcome)
  saving.changed()
  await vi.advanceTimersByTimeAsync(1600)
  saving.changed()
  await vi.advanceTimersByTimeAsync(20_000)
  await saving.copy(vi.fn())

  expect(saving.store.get().state).toBe(outcome)
  expect(sent.map(({ type }) => type)).toEqual(['save', 'copy'])
  expect(kept).not.toHaveBeenCalled()
})

test('an export that fails is told and sends nothing', async () => {
  const { sent, saving } = started('saved')
  const failed = vi.fn()
  const files = Array.from({ length: 31 }, (_, at) => ({ name: `${at}.pdf`, bytes: new Uint8Array([1]) }))

  await saving.export(files, failed)
  await saving.export(files.slice(0, 1), failed)

  expect(failed).toHaveBeenCalledExactlyOnceWith(new Error('too_many'))
  expect(sent).toEqual([{ type: 'export', data: { uploads: ['up-0.pdf'], names: ['0.pdf'] } }])
})

test('leaving waits for a save that is under way and says whether all is kept', async () => {
  const { sent, saving } = started('saved')
  saving.changed()
  await vi.advanceTimersByTimeAsync(1500)
  saving.changed()
  const leaving = saving.now()
  await vi.advanceTimersByTimeAsync(10)

  expect(await leaving).toBe(true)
  expect(sent.map(({ type }) => type)).toEqual(['save', 'save'])
})

test('leaving with a file somebody else changed says that it is not kept', async () => {
  const { saving } = started('conflict')
  saving.changed()
  const leaving = saving.now()
  await vi.advanceTimersByTimeAsync(10)

  expect(await leaving).toBe(false)
})

test('an export can go to the computer, and waits for a click when the browser wants one', async () => {
  let may = false
  const { sent, saving } = started('saved', async () => (may ? undefined : Promise.reject(new Error('no click'))))
  const file = { name: 'Trip.docx', bytes: new Uint8Array([1]) }
  saving.made.set({ here: true })

  await saving.export([file], vi.fn())
  expect(saving.made.get()).toMatchObject({ waiting: file, given: null })
  may = true
  await saving.give(file)
  expect(saving.made.get()).toMatchObject({ waiting: null, given: 'Trip.docx' })
  await saving.export([file, file], vi.fn())
  expect(sent.map(({ type }) => type)).toEqual(['export'])
})

test('what somebody else saved is taken in and one\'s own is saved on top', async () => {
  const { sent, saving, kept, newer } = started(['conflict', 'conflict', 'saved'])
  saving.changed()
  await vi.advanceTimersByTimeAsync(1700)

  expect(saving.store.get().state).toBe('saved')
  expect([sent.length, newer.mock.calls.length, kept.mock.calls.length]).toEqual([3, 2, 1])
})

test('news are taken in at rest, and a change made meanwhile is still saved', async () => {
  const { sent, saving, newer } = started(['saved'])
  newer.mockImplementation(() => new Promise((resolve) => setTimeout(() => resolve(true), 3000)))
  saving.pull()
  saving.changed()
  saving.pull()
  await vi.advanceTimersByTimeAsync(1600)
  expect(sent).toEqual([])

  await vi.advanceTimersByTimeAsync(2000)

  expect([sent.length, newer.mock.calls.length, saving.store.get().state]).toEqual([1, 1, 'saved'])
})

async function minute(saving: Saving): Promise<void> {
  for (let at = 0; at < 60_000; at += 250) {
    saving.changed()
    await vi.advanceTimersByTimeAsync(250)
  }
}

test('a change is on its way half a second later, and every three seconds while changes go on', async () => {
  const { sent, saving } = started('saved')
  saving.changed()
  await vi.advanceTimersByTimeAsync(400)
  expect(sent.length).toBe(0)
  await vi.advanceTimersByTimeAsync(150)
  expect(sent.length).toBe(1)

  await minute(saving)

  expect(sent.length).toBeGreaterThanOrEqual(18)
  expect(sent.length).toBeLessThanOrEqual(22)
})

test('a large file takes no more than a fifth of the time, and leaving does not wait for that', async () => {
  const { sent, saving } = started('saved', undefined, 1000)
  await minute(saving)
  expect(sent.length).toBeGreaterThanOrEqual(9)
  expect(sent.length).toBeLessThanOrEqual(13)

  await vi.advanceTimersByTimeAsync(10_000)
  const before = sent.length
  saving.changed()
  await vi.advanceTimersByTimeAsync(1100)
  saving.changed()
  void saving.now()
  await vi.advanceTimersByTimeAsync(1100)

  expect(sent.length - before).toBe(2)
})

const SCAN = 142_000_000

const HALF_OF_THE_HOUR = 5 * 1024 ** 3

const busily = async (saving: Saving, seconds: number) => {
  for (let at = 0; at < seconds; at += 2) {
    saving.changed()
    await vi.advanceTimersByTimeAsync(2000)
  }
}

test('the first changes of a large file go as fast as those of a small one', async () => {
  const { sent, saving } = started('saved', undefined, 2300, 200_000_000, 199_999_000)
  for (let change = 1; change <= 10; change += 1) {
    saving.changed()
    await vi.advanceTimersByTimeAsync(3000)
    expect([sent.length, saving.store.get().state]).toEqual([change, 'saved'])
  }
})

test('an end that takes long to send leaves room for other things, as a whole file does', async () => {
  const { sent, saving } = started('saved', undefined, 2000, 30_000_000, 10_000_000)
  await busily(saving, 60)
  expect(sent.length).toBeLessThanOrEqual(7)
})

test.each([20_000_000, SCAN, 200_000_000])('a file of %i bytes takes at most half of what an hour allows, and its saves go on all the time', async (size) => {
  const { sent, saving } = started('saved', undefined, 1, size, size - 10)
  const upTo: number[] = [0]
  for (let part = 0; part < 24; part += 1) {
    await busily(saving, 300)
    upTo.push(sent.length)
  }

  const inAnyHour = upTo.slice(12).map((count, at) => (count - (upTo[at] ?? 0)) * size)
  expect(Math.max(...inAnyHour)).toBeLessThanOrEqual(HALF_OF_THE_HOUR)
  const perTenMinutes = upTo.slice(2).map((count, at) => count - (upTo[at] ?? 0))
  expect(Math.min(...perTenMinutes)).toBeGreaterThanOrEqual(1)
})

test.each([[1024 ** 3, 3], [3 * 1024 ** 3, 1]])('no change of a file of %i bytes waits longer than five minutes after save %i', async (size, before) => {
  const { sent, saving } = started('saved', undefined, 1, size, size - 10)
  await busily(saving, before * 2)
  expect(sent.length).toBe(before)
  saving.changed()
  await vi.advanceTimersByTimeAsync(290_000)
  expect([sent.length, saving.store.get().state]).toEqual([before, 'changed'])

  await vi.advanceTimersByTimeAsync(11_000)

  expect([sent.length, saving.store.get().state]).toEqual([before + 1, 'saved'])
})

test('a save that was not taken does not count', async () => {
  const { sent, saving } = started(['later', 'later', 'saved'], undefined, 1, 2_000_000_000, 1_999_999_990)
  saving.changed()
  await vi.advanceTimersByTimeAsync(31_000)
  expect([sent.length, saving.store.get().state]).toEqual([3, 'saved'])

  saving.changed()
  await vi.advanceTimersByTimeAsync(3000)

  expect(sent.length).toBe(4)
})

test('while a change waits for its turn it is not called saved, and hiding the window sends it at once', async () => {
  const { sent, saving } = started('saved', undefined, 1, SCAN)
  await busily(saving, 120)
  const before = sent.length
  saving.changed()
  await vi.advanceTimersByTimeAsync(20_000)
  expect([sent.length, saving.store.get().state]).toEqual([before, 'changed'])

  void saving.now()
  await vi.advanceTimersByTimeAsync(10)

  expect([sent.length, saving.store.get().state]).toEqual([before + 1, 'saved'])
})

test('a click beside the page does not send a large file again before its turn', async () => {
  const { sent, saving } = started('saved', undefined, 1, SCAN)
  saving.changed()
  saving.left()
  await vi.advanceTimersByTimeAsync(10)
  expect(sent.length).toBe(1)
  await busily(saving, 120)
  const before = sent.length
  saving.changed()
  saving.left()
  await vi.advanceTimersByTimeAsync(20_000)
  expect(sent.length).toBe(before)

  await vi.advanceTimersByTimeAsync(300_000)

  expect(sent.length).toBe(before + 1)
})

test('only the end of the file is sent, with where it belongs', async () => {
  const { sent, saving, content } = started('saved', undefined, 1, 100, 90)
  saving.changed()
  await vi.advanceTimersByTimeAsync(1600)

  expect(sent).toEqual([{ type: 'save', data: { uploads: ['up-Trip.pdf'], version: 'v1', kept: 90 } }])
  expect((await content.mock.results[0]?.value).bytes.length).toBe(10)
})

test('when the end is not taken the whole file follows at once', async () => {
  const { sent, saving, newer } = started(['whole', 'saved'], undefined, 1, 100, 90)
  saving.changed()
  await vi.advanceTimersByTimeAsync(1600)

  expect(sent.map(({ data }) => (data as { kept: number | null }).kept)).toEqual([90, null])
  expect([saving.store.get().state, newer.mock.calls.length]).toEqual(['saved', 0])
})

test('when the server has no room for it right now, the end is sent again later and never the whole file', async () => {
  const { sent, saving } = started(['later', 'saved'], undefined, 1, 100, 90)
  saving.changed()
  await vi.advanceTimersByTimeAsync(1600)
  expect([sent.length, saving.store.get().state]).toEqual([1, 'failed'])

  await vi.advanceTimersByTimeAsync(15_000)

  expect(sent.map(({ data }) => (data as { kept: number | null }).kept)).toEqual([90, 90])
  expect(saving.store.get().state).toBe('saved')
})

test('a copy is always the whole file', async () => {
  const { saving, content } = started('saved', undefined, 1, 100, 90)
  await saving.copy(vi.fn())
  expect(content.mock.calls).toEqual([[true]])
})
