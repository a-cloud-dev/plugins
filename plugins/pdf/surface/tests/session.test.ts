import { expect, test } from 'vitest'
import { Session } from '../pdf/session.ts'

const VIEW = { pages: [], comments: [], fields: [], state: {} }

function engine(kind: string) {
  const answers: Record<string, unknown> = kind === 'view' ? { open: VIEW } : { open: VIEW, stamp: 7, save: new Uint8Array([9, 9]) }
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

  expect(await session.saved()).toEqual({ bytes, stamp: 0 })
  expect(await session.ready()).toBe(true)
  expect(await session.saved()).toEqual({ bytes: new Uint8Array([9, 9]), stamp: 7 })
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
