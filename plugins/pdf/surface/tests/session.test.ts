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
