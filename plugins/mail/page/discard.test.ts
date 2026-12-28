import { expect, test, vi } from 'vitest'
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

test('a draft discarded while it is written comes back in its window with what was typed', async () => {
  const page = await mail({ compose: 'new' }, (visit) => (visit.path === '/drafts' ? { value: { draft: '9', line: 'l', files: [], split: false, lost: [] } } : {}))
  await page.press(page.find('IconButton', 'Discard draft'))
  expect(page.find('Toast').props).toMatchObject({ message: 'Draft discarded' })
  expect(page.find('Toast').props.action).toBeUndefined()
  await page.press(page.find('NavAction', 'Write'))
  await page.fire(page.find('TextField', 'Subject'), 'change', 'Rowing')
  await page.press(page.find('IconButton', 'Discard draft'))
  expect(page.all('DockWindow')).toHaveLength(0)
  await vi.waitFor(() => expect(page.all('Toast').map((one) => one.props.action)).toContain('Undo'))
  await page.fire(page.all('Toast').find((one) => one.props.action === 'Undo') ?? page.find('Toast'), 'action', null)
  expect(page.find('TextField', 'Subject').props.value).toBe('Rowing')
  await vi.waitFor(() => expect(found(page.visits, '/drafts').at(-1)).toMatchObject({ data: { subject: 'Rowing' } }), 4000)
})

test('the keyboard starts at the first thing that is still missing', async () => {
  const startOf = async (changes: object) => {
    const page = await mail({ compose: '9' }, (visit) => (visit.path === '/drafts/9' ? { value: { ...draft, ...changes } } : {}))
    await vi.waitFor(() => expect(page.all('DockWindow')).toHaveLength(1))
    return [page.find('PeopleField', 'To'), page.find('TextField', 'Subject'), page.find('RichText', 'Message')].map((one) => one.props.autoFocus === true)
  }
  expect(await startOf({ to: [] })).toEqual([true, false, false])
  expect(await startOf({ subject: '' })).toEqual([false, true, false])
  expect(await startOf({})).toEqual([false, false, true])
})
