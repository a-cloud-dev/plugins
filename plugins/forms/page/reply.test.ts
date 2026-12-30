import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'

const said = [
  { item: 'a', kind: 'short', title: 'Name', words: 'Rosa', files: [] },
  { item: 'b', kind: 'date', title: 'From', words: '2027-01-04', files: [] },
  { item: 'c', kind: 'short', title: 'Wish', words: '', files: [] },
]
const data = { code: 'abcdef', form: 1, title: 'Request', name: 'Rosa Beck', person: '7', sent_at: null, changed_at: null, said, marks: null, state: '', rev: 1, steps: [], turns: [], maker: true, decides: false, own: false, changes: false, earlier: null, later: null }

const begins = async (part: Partial<typeof data>) => (await openPage({ view: 'Reply', locale: 'en', data: { ...data, ...part } })).all('Begin')

test('who reads an answer can begin something with it', async () => {
  const [begin] = await begins({})
  expect(begin?.props.with).toEqual({ title: 'Request: Rosa Beck', text: 'Name: Rosa\nFrom: Jan 4, 2027', about: { title: 'Request: Rosa Beck', to: '/a/abcdef' }, people: ['7'] })
})

test('one who only answered is not asked', async () => {
  expect(await begins({ maker: false, own: true })).toHaveLength(0)
})

test('a decision on an older state is refused, and the newer one is shown', async () => {
  const refused = 'The request has changed since you opened it.'
  const sent: unknown[] = []
  const waiting = { ...data, state: 'waiting', decides: true }
  const newer = { ...waiting, rev: 2, said: [{ item: 'a', kind: 'short', title: 'Name', words: 'Tom', files: [] }] }
  const shown = await openPage({ view: 'Reply', locale: 'en', data: waiting, visit: ({ method, data: body }) => {
    if (method !== 'post') return { data: newer }
    sent.push(body)
    return { errors: { '': refused } }
  } })
  await shown.press(shown.find('Button', 'Agree'))
  expect(sent).toEqual([{ word: 'yes', words: '', rev: 1 }])
  const texts = JSON.stringify([...shown.all('Property'), ...shown.all('Text'), ...shown.all('Toast')].map(({ props, children }) => [props, children]))
  expect(texts).toContain('Tom')
  expect(texts).toContain(refused)
  shown.close()
})
