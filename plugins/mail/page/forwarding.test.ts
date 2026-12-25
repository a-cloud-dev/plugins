import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { found, frame } from './testkit.ts'

const absence = { enabled: false, subject: '', text: '', start: null, end: null, known: false }
const settings = (forwards: object[], confirmed: string[], visit?: (visit: Visit) => Reply) =>
  openPage({ view: 'Setup', data: JSON.parse(JSON.stringify({ frame: { ...frame, forwards: confirmed }, tab: 'filters', filters: [], forwards, templates: [], imports: [], subscriptions: [], absence })), locale: 'en', visit })
const tom = { id: 4, address: 'tom@example.net', confirmed: false, everything: false }

test('an address is added, and nothing goes there before its code', async () => {
  const page = await settings([tom], [], (visit) => (visit.path === '/forwards/4/code' ? { value: false } : {}))
  expect(page.all('Switch')).toHaveLength(0)
  await page.press(page.find('Button', 'Add an address'))
  await page.fire(page.find('TextField', 'Mail address'), 'change', 'mia@example.net')
  await page.press(page.find('Button', 'Send code'))
  expect(found(page.visits, '/forwards')[0]).toMatchObject({ data: { address: 'mia@example.net' } })
  await page.press(page.find('Button', 'Enter code'))
  await page.fire(page.find('TextField', 'Code'), 'change', '123456')
  await page.press(page.find('Button', 'Confirm'))
  expect(found(page.visits, '/forwards/4/code')[0]).toMatchObject({ data: { code: '123456' } })
  expect(page.find('TextField', 'Code').props.error).toBe('This is not the code.')
})

test('a confirmed address takes all mail or that of a filter', async () => {
  const page = await settings([{ ...tom, confirmed: true }], [tom.address])
  await page.fire(page.find('Switch', 'Forward all new mail'), 'change', true)
  expect(page.visits.at(-2)).toMatchObject({ method: 'put', path: '/forwards/4', data: { on: true } })
  await page.press(page.find('Button', 'New filter'))
  await page.fire(page.find('TextField', 'From'), 'change', 'news@example.net')
  await page.fire(page.find('Select', 'Forward to'), 'change', tom.address)
  await page.press(page.find('Button', 'Save'))
  expect(found(page.visits, '/filters')[0]).toMatchObject({ data: { actions: { forward: tom.address } } })
})
