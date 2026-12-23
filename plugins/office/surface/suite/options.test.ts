import { expect, test } from 'vitest'
import type { Session } from '../core/session.ts'
import { keptFrom, Options, type Correcting } from './options.ts'

const CORRECTING: Correcting = { id: 'correct', groups: [], add: ({ from, to }) => ({ add: [from, to] }), remove: (from) => ({ remove: from }), entries: () => [] }

function session() {
  const asked: unknown[] = []
  const attempt = (id: string, params = {}) => (asked.push([id, params]), Promise.resolve({ value: {}, refused: null }))
  return { asked, session: { attempt } as unknown as Session }
}

test('what was kept is applied to a file opened later', async () => {
  const kept: string[] = []
  const first = new Options(CORRECTING, '', (content) => kept.push(content))
  const one = session()
  await first.switch(one.session, 'dashes', false)
  await first.add(one.session, { from: 'mfg', to: 'Mit freundlichen Grüßen' })
  await first.remove(one.session, 'teh')

  const two = session()
  await new Options(CORRECTING, kept.at(-1) ?? '', () => undefined).apply(two.session)

  expect(two.asked).toEqual([
    ['correct', { dashes: false }],
    ['correct', { remove: 'teh' }],
    ['correct', { add: ['mfg', 'Mit freundlichen Grüßen'] }],
  ])
})

test('an own entry that is removed leaves nothing behind', async () => {
  const kept: string[] = []
  const options = new Options(CORRECTING, '', (content) => kept.push(content))
  await options.add(session().session, { from: 'mfg', to: 'x' })
  await options.remove(session().session, 'mfg')

  expect(keptFrom(kept.at(-1) ?? '')).toEqual({ switches: {}, added: [], removed: [] })
})

test('broken content is the same as none', () => {
  expect(keptFrom('{')).toEqual({ switches: {}, added: [], removed: [] })
})
