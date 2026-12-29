import { expect, test, vi } from 'vitest'
import { found, mail, open } from './testkit.ts'

const LATER = '2099-01-04T07:00:00.000Z'
const labelsOf = (choices: unknown) => (choices as { label: string }[]).map(({ label }) => label)

test('mails and their heads are as high as what they show', async () => {
  const page = await mail({ open })
  const drawn = page.all('Surface').filter((one) => one.props.name !== 'list')
  expect(drawn.map((one) => one.props.height)).toEqual(['content', 'content'])
})

test('b asks when a mail shall come back, and the answer closes the question', async () => {
  const page = await mail({ open })
  const asked = () => page.all('MomentPicker').find((one) => one.props.open !== undefined)
  expect(asked()?.props.open).toBe(false)
  await page.press(page.find('Hotkey', 'Snooze'))
  expect(asked()?.props).toMatchObject({ label: 'Snooze', open: true })
  expect(labelsOf(asked()?.props.choices)).toContain('Tomorrow')
  await page.fire(page.all('MomentPicker').filter((one) => one.props.open)[0]!, 'choose', LATER)
  expect(found(page.visits, '/do')[0]).toMatchObject({ data: { act: 'snooze', talks: ['5'], value: LATER } })
  expect(asked()?.props.open).toBe(false)
})

test('closing the question changes nothing', async () => {
  const page = await mail({ open })
  await page.press(page.find('Hotkey', 'Snooze'))
  await page.fire(page.all('MomentPicker').filter((one) => one.props.open)[0]!, 'close', null)
  expect(page.all('MomentPicker').some((one) => one.props.open)).toBe(false)
  expect(found(page.visits, '/do')).toEqual([])
})

test('a moment for sending later is what the mail is sent with', async () => {
  const page = await mail({ open }, (visit) => (visit.path === '/drafts' ? { value: { draft: 'd1', files: [] } } : {}))
  await page.fire(page.find('Surface', 'Lena Park'), 'message', { type: 'answer', data: '' })
  await page.fire(page.find('MomentPicker', 'Send later'), 'choose', LATER)
  await vi.waitFor(() => expect(found(page.visits, '/send')[0]?.data).toMatchObject({ send_at: LATER }))
})

test('a label a filter needs is made where it is chosen', async () => {
  const boats = { id: 9, keyword: 'l-boats', name: 'Boats', colour: 'blue', hidden: false }
  const page = await mail({ query: 'from:lena' }, (visit) => (visit.path === '/labels' ? { value: boats } : {}))
  await page.press(page.find('Button', 'New filter'))
  await page.fire(page.find('MultiSelectField', 'Labels'), 'create', 'Boats')
  expect(page.find('MultiSelectField', 'Labels').props).toMatchObject({ values: ['l-boats'], options: [{ label: 'Trips' }, { value: 'l-boats', label: 'Boats' }] })
})
