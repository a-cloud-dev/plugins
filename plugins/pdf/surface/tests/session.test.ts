import { expect, test, vi } from 'vitest'
import { Session } from '../pdf/session.ts'

const VIEW = { pages: [], comments: [], fields: [], state: {} }

function engine(kind: string) {
  const answers: Record<string, unknown> = kind === 'view' ? { open: VIEW } : { open: VIEW, save: [7, 3, new Uint8Array([9, 9])] }
  return {
    call: async (method: string) => {
      if (!(method in answers)) throw new Error(`the engine has no ${method}`)
      return answers[method]
    },
    stop: () => undefined,
  }
}

test('a file that was only read can be copied as it is, a changed one as it was changed', async () => {
  const bytes = new Uint8Array([37, 80, 68, 70])
  const start = async (kind: string) => engine(kind) as never
  const session = await Session.open(start, engine('view') as never, { name: 'Trip.pdf', person: 'Ada Example', bytes })

  expect(await session.saved(false)).toEqual({ bytes, stamp: 0, kept: 0 })
  expect(await session.ready()).toBe(true)
  expect(await session.saved(false)).toEqual({ bytes: new Uint8Array([9, 9]), stamp: 7, kept: 3 })
})

test('a protected file allows nothing until its limits are known', async () => {
  const known = { ...VIEW, state: { allows: { print: true, copy: false } } }
  const answering = (view: unknown) => ({ call: async () => view, stop: () => undefined }) as never
  const file = { name: 'Trip.pdf', person: 'Ada Example', bytes: new TextEncoder().encode('trailer << /Encrypt 9 0 R >>') }
  const session = await Session.open(async () => answering(known), answering({ ...VIEW, state: undefined }), file)
  const allows = () => session.store.get().view.state?.allows

  expect(allows()).toMatchObject({ print: false, copy: false, change: false })
  await session.ready()
  expect(allows()).toMatchObject({ print: true, copy: false })
})

test('the password for changes opens the limits without counting as a change', async () => {
  const allowing = (protect: boolean) => ({ ...VIEW, state: { allows: { protect } } })
  const answering = { call: async (method: string, word: string) => (method === 'open' ? allowing(false) : word === 'right' ? allowing(true) : Promise.reject(new Error('password_wrong'))), stop: () => undefined }
  const start = async () => answering as never
  const session = await Session.open(start, await start(), { name: 'Trip.pdf', person: 'Ada Example', bytes: new Uint8Array([37]) })
  let changes = 0
  session.onChange = () => (changes += 1)
  const { store } = session

  await session.unlock('wrong')
  expect([store.get().refused, store.get().view.state?.allows.protect]).toEqual(['password_wrong', false])
  await session.unlock('right')
  expect([store.get().view.state?.allows.protect, changes]).toEqual([true, 0])
})

test('a change counts as unsaved from its first moment, also while the editor loads', async () => {
  const held: (() => void)[] = []
  const acted = { changed: false, view: VIEW, notices: [], redraw: [] }
  const answering = { call: async (method: string) => (method === 'act' ? new Promise((resolve) => held.push(() => resolve(acted))) : VIEW), stop: () => undefined } as never
  const session = await Session.open(async () => answering, answering, { name: 'Trip.pdf', person: 'Ada Example', bytes: new Uint8Array([37]) })
  const working = () => session.store.get().working

  expect(working()).toBe(0)
  const done = session.act({ on: 'content', do: 'text' } as never)
  expect(working()).toBe(1)
  await expect.poll(() => held.length).toBe(1)
  expect(working()).toBe(1)
  held[0]?.()
  await done
  expect(working()).toBe(0)
})

const FILE = () => ({ name: 'Trip.pdf', person: 'Ada Example', bytes: new Uint8Array([37]) })
const ACTED = { changed: true, view: VIEW, notices: [], redraw: [] }

test('the tools are loaded ahead and the first change needs no line any more', async () => {
  const answering = { call: async (method: string) => (method === 'act' ? ACTED : VIEW), stop: () => undefined } as never
  let line = true
  const start = vi.fn(async () => (line ? answering : Promise.reject(new Error('unloaded'))))
  const session = await Session.open(start, answering, FILE())
  await session.warm()
  await session.warm()
  expect([start.mock.calls.length, session.store.get().editing]).toEqual([1, 'no'])
  line = false

  expect(await session.act({ on: 'comment', do: 'note' })).toBe(ACTED)
  expect(start).toHaveBeenCalledOnce()
})

test('tools that cannot be loaded are told before the first change, and tried again', async () => {
  const answering = { call: async () => VIEW, stop: () => undefined } as never
  let line = false
  const session = await Session.open(async () => (line ? answering : Promise.reject(new Error('unloaded'))), answering, FILE())
  const { store } = session
  await session.warm()
  expect([store.get().lacking, store.get().refused]).toEqual([true, null])
  line = true
  await session.warm()

  expect(store.get().lacking).toBe(false)
})

test('an order that looks up its aim waits for the changes of others, one with an old aim is refused', async () => {
  let merged: (view: unknown) => void = () => undefined
  const orders: unknown[] = []
  const call = async (method: string, order: unknown) => {
    if (method === 'merge') return new Promise((resolve) => (merged = resolve))
    if (method === 'act') orders.push(order)
    return method === 'act' ? ACTED : VIEW
  }
  const answering = { call, stop: () => undefined } as never
  const session = await Session.open(async () => answering, answering, FILE())
  await session.ready()
  const merging = session.merge(new Uint8Array([38]))
  await new Promise((resolve) => setTimeout(resolve))

  const late = session.act(() => ({ on: 'comment', do: 'write', index: 4 }))
  expect(await session.act({ on: 'comment', do: 'write', index: 3 })).toBe(null)
  expect([session.store.get().working, orders]).toEqual([1, []])
  merged(ACTED)
  await merging
  await late

  expect(orders).toEqual([{ on: 'comment', do: 'write', index: 4 }])
})

test('a refusal goes to the one who asked, if they want it', async () => {
  const answering = { call: async (method: string) => (method === 'act' ? Promise.reject(new Error('format: 12.')) : VIEW), stop: () => undefined } as never
  const session = await Session.open(async () => answering, answering, FILE())
  const told = vi.fn()
  await session.act({ on: 'form', do: 'write' }, undefined, told)
  expect([told.mock.calls, session.store.get().refused]).toEqual([[['format: 12.']], null])
  await session.act({ on: 'form', do: 'write' })

  expect(session.store.get().refused).toBe('format: 12.')
})

test('while the person is asked about a signed file nothing is saved, and the session says so', async () => {
  const answering = { call: async (method: string) => (method === 'act' ? ACTED : VIEW), stop: () => undefined } as never
  const session = await Session.open(async () => answering, answering, FILE())
  session.signed = true
  const answers: ((may: boolean) => void)[] = []
  session.mayBreak = () => new Promise((resolve) => void answers.push(resolve))
  const asking = () => session.store.get().asking

  const left = session.act({ on: 'comment', do: 'note' })
  await expect.poll(asking).toBe(true)
  answers[0]?.(false)
  expect([await left, asking()]).toEqual([null, false])

  const made = session.act({ on: 'comment', do: 'note' })
  await expect.poll(asking).toBe(true)
  answers[1]?.(true)
  expect([await made, asking()]).toEqual([ACTED, false])
})
