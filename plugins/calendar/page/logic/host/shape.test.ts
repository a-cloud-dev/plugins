import { expect, test } from 'vitest'
import { answer, call, connect } from './link'
import { having, listOf, words } from './shape'

type Party = { id: string; name: string }
const parties = listOf(having<Party>('id', 'name'))

function answering(data: unknown) {
  connect((type, sent) => {
    if (type === 'ask' && 'id' in sent && typeof sent.id === 'number') answer({ id: sent.id, data })
  })
}

test('an answer in the expected form arrives as it is', async () => {
  answering([{ id: 'mia', name: 'Mia' }])
  expect(await call('get', '/people', parties)).toEqual([{ id: 'mia', name: 'Mia' }])
})

test.each([[{ events: [] }], [[{ id: 'mia' }]], [null]])('an answer in another form is refused instead of breaking the page later: %j', async (data) => {
  answering(data)
  await expect(call('get', '/people', parties)).rejects.toMatchObject({ reason: 'unreadable' })
})

test('a list of words is told from a list of numbers', () => {
  expect([listOf(words)(['a']), listOf(words)([1])]).toEqual([true, false])
})
