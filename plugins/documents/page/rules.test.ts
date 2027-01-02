import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { FIELDS, row, shelf } from './sample.ts'
import { NOTHING } from './screens/wanted.ts'

const RULE = { id: 7, moment: 'day' as const, base: 'date' as const, days: -3, sender: 3, words: 'Miete', is_kind: null, has_tag: null, place: 99, names: null, kind: null, tag: 4, takes: 6, tells_me: true, people: [{ id: '2', name: 'Ada' }], note: 'Zahlen', if_field: 21, if_holds: null, if_least: '10.5', if_most: null, own: 22, own_text: 'yes', day_field: null }

test('a rule is changed with all it had', async () => {
  const visit = ({ path }: { path: string }) => (path === '/rules/tried' ? { value: 2 } : {})
  const page = await openPage({ view: 'Shelf', data: shelf({ rules: [RULE], fields: FIELDS }), locale: 'en', visit })
  const item = page.all('NavItem').find(({ props }) => props.icon === 'bell')
  expect(item?.props.label).toBe('Hafenwerk + Miete + Folder is missing + Cost from 10.5 + 3 days before → Tax, Paid: Yes, without House, tell')
  if (!item) return
  await page.fire(item, 'choose', 'change')
  await page.fire(page.find('TextField', 'Days'), 'change', 'x')
  expect(page.find('Dialog', 'Change the rule').props.confirm).toMatchObject({ disabled: true })
  await page.fire(page.find('TextField', 'Days'), 'change', '5')
  await page.fire(page.find('Dialog', 'Change the rule'), 'confirm', null)

  const { id, ...same } = RULE
  expect(page.visits.find(({ method }) => method === 'put')).toMatchObject({ path: '/rules/7', data: { ...same, if_holds: '', if_most: '', days: -5, sender: 'Hafenwerk', is_kind: '', has_tag: '', names: '', kind: '', tag: 'Tax', takes: 'House', people: ['2'] } })
  page.close()
})

test('a notice opens its document', async () => {
  const page = await openPage({ view: 'Shelf', data: shelf({ wanted: { ...NOTHING, one: 2 }, rows: [row(2)] }) })

  expect(page.all('SidePanel')).toHaveLength(1)
  page.close()
})
