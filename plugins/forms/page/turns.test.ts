import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'

const reply = { code: 'abcdef', form: 1, title: 'Request', name: 'Rosa Beck', person: '7', sent_at: null, changed_at: null, said: [], marks: null, state: 'waiting', rev: 1, steps: [], turns: ['Ada', 'Cleo'], maker: true, decides: false, own: false, changes: false, earlier: null, later: null }
const frame = { id: 1, title: 'Request', state: 'open', edit: true, share: true, answers: true, owner: true }
const row = { code: 'abcdef', name: 'Rosa Beck', sent_at: null, said: [], state: 'waiting', left: true, points: null, of: null }
const answers = { frame, part: 'list', names: true, total: 1, hidden: 0, from: 0, item: '', is: '', items: [], linked: null, tell: '', summary: [], rows: [row] }
const rules = { names: true, once: false, change: false, from: null, until: null, most: null, closed: '', thanks: '', progress: true, quiz: false, marks_now: false, approval: true }
const settings = { frame, rules, answered: true, approvers: [{ id: 'person-1', name: 'Ada', group: false }], undecided: false, left: 2, turnout: null }

const shown = async (view: string, data: Parameters<typeof openPage>[0]['data'], locale = 'en') => {
  const page = await openPage({ view, locale, data })
  const said = JSON.stringify([...page.all('Text'), ...page.all('Callout'), ...page.all('ListItem')].map(({ props, children }) => [props, children]))
  page.close()
  return said
}

test('a request says whose turn it is', async () => {
  expect(await shown('Reply', reply)).toContain('Still to decide: Ada, Cleo')
  expect(await shown('Reply', { ...reply, state: 'asked' }, 'de')).toContain('Rosa Beck ist dran und beantwortet die Rückfrage.')
  expect(await shown('Reply', { ...reply, state: 'yes', turns: [] })).not.toContain('left to decide')
})

test('a request nobody is left for says so', async () => {
  expect(await shown('Reply', { ...reply, turns: [] })).toContain('Nobody is left to decide.')
  expect(await shown('Reply', { ...reply, turns: [], state: 'asked' }, 'de')).toContain('Niemand ist mehr da, der entscheiden kann.')
})

test('the list and the settings show requests nobody is left for', async () => {
  expect(await shown('Answers', answers)).toContain('Nobody left to decide')
  expect(await shown('Answers', { ...answers, rows: [{ ...row, left: false }] })).toContain('Not decided yet')
  expect(await shown('Settings', settings)).toContain('Nobody is left to decide on 2 requests')
  expect(await shown('Settings', { ...settings, left: 0 })).not.toContain('left to decide')
})
