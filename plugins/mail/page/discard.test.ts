import { expect, test } from 'vitest'
import { doc, found, lena, list, mail } from './testkit.ts'

const draft = { draft: '9', from: 'ada@example.org', to: [lena], cc: [], bcc: [], subject: 'Rowing', body: doc('At six.'), files: [], signature: 0, quote: { message: '', answers: '', forward: false } }

test('drafts are discarded from their list, with undo and without a question', async () => {
  const page = await mail({ place: 'drafts', list: { ...list, rows: list.rows.map((one, at) => ({ ...one, message: `${9 + at}` })) } }, (visit) => (visit.path === '/drafts/9' ? { value: draft } : visit.path === '/do' ? { value: { moved: [] } } : {}))
  const tell = (type: string, data: unknown = '') => page.fire(page.find('Surface', 'Messages'), 'message', { type, data: data as string })
  await tell('open', '5')
  expect(page.all('DockWindow')).toHaveLength(1)
  await tell('choose', { id: '5' })
  await tell('choose', { id: '6' })
  await page.press(page.find('Button', 'Discard drafts'))
  expect(found(page.visits, '/do').map((visit) => visit.data)).toMatchObject([{ act: 'trash', talks: ['5', '6'], place: 'drafts' }])
  expect(page.find('Toast').props).toMatchObject({ message: '2 drafts discarded', action: 'Undo' })
  expect(page.all('DockWindow')).toHaveLength(0)
  expect(page.all('Dialog').filter((one) => one.props.open)).toHaveLength(0)
})

test('keys that move a whole conversation rest where only drafts or scheduled mail stand', async () => {
  for (const place of ['drafts', 'scheduled']) {
    const page = await mail({ place })
    const tell = (type: string, data = '') => page.fire(page.find('Surface', 'Messages'), 'message', { type, data })
    await tell('lead')
    for (const key of ['e', '!', 'm', ...(place === 'scheduled' ? ['#'] : [])]) await tell('key', key)
    expect(found(page.visits, '/do')).toEqual([])
  }
})
