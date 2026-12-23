import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { Saving } from '../core/saving.ts'

type Heard = { type: string; data: unknown }

function started(answer: string, download: () => Promise<void> = async () => undefined) {
  const sent: Heard[] = []
  let hear: (message: Heard) => void = () => undefined
  const surface = {
    send: (type: string, data: unknown = null) => {
      sent.push({ type, data })
      if (type === 'save') setTimeout(() => hear({ type: 'saved', data: answer }), 1)
    },
    download,
    upload: async (name: string) => `up-${name}`,
    onMessage: (listener: typeof hear) => ((hear = listener), () => undefined),
  }
  const kept = vi.fn()
  const saving = new Saving(surface as never, { name: 'Trip.pdf', settled: async () => undefined, bytes: async () => new Uint8Array([1]), kept }, true)
  return { sent, saving, kept }
}

beforeEach(() => void vi.useFakeTimers())
afterEach(() => void vi.useRealTimers())

test('a change is saved by itself after a rest', async () => {
  const { sent, saving, kept } = started('saved')
  saving.changed()
  expect(saving.store.get().state).toBe('changed')

  await vi.advanceTimersByTimeAsync(1600)

  expect(sent).toEqual([{ type: 'save', data: { uploads: ['up-Trip.pdf'] } }])
  expect([saving.store.get().state, kept.mock.calls.length]).toEqual(['saved', 1])
})

test('after a conflict nothing is written any more, but a copy can be kept', async () => {
  const { sent, saving, kept } = started('conflict')
  saving.changed()
  await vi.advanceTimersByTimeAsync(1600)
  saving.changed()
  await vi.advanceTimersByTimeAsync(20_000)
  await saving.copy(vi.fn())

  expect(saving.store.get().state).toBe('conflict')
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
