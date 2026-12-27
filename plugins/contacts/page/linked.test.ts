import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { NOTHING, type FrameData } from './shared/types.ts'

const frame: FrameData = { books: [{ id: 'b1', name: 'Contacts', description: '', colour: '#427bfa', role: 'owner', owner: 'Anna', usual: true, count: 2, shares: [] }], labels: [], prefs: { sort: 'first', columns: ['email', 'phone'] }, total: 2, undo: null, has_written: true }
const fields = { ...NOTHING, name: 'Ida Lund', given: 'Ida', family: 'Lund', emails: [{ label: 'work', value: 'ida@example.com' }] }
const person = { id: 1, version: 'v1', book: 'b1', book_name: 'Contacts', can_write: true, fields, photo: false, updated_at: '2026-01-01T00:00:00Z', reference: '/person?book=b1&uid=u1', damaged: false, hidden: false }
const LONG = `${'l'.repeat(488)}@example.com`

test('an address too long for a link is still shown and copied, and the page stays', async () => {
  const held = { ...person, fields: { ...fields, emails: [{ label: '', value: LONG }, { label: '', value: 'ida@example.com' }] } }
  const page = await openPage({ view: 'Person', data: JSON.parse(JSON.stringify({ frame, person: held })) })
  const rows = page.all('ListItem').map((row) => row.props)
  expect(rows.find((row) => row.copy === LONG)?.to).toBeUndefined()
  expect(rows.find((row) => row.copy === 'ida@example.com')?.to).toBe('mailto:ida@example.com')
})

test.each([true, false])('a person is starred with one press, on a phone beside the picture (narrow: %s)', async (narrow) => {
  const page = await openPage({ view: 'Person', data: JSON.parse(JSON.stringify({ frame, person })), narrow })
  const inBar = page.find('AppHeader').children.map(String)
  const star = page.find('IconButton', 'Star')
  expect(JSON.stringify(inBar).includes(String(star.id))).toBe(!narrow)
  await page.press(star)
  expect(page.visits.findLast((visit) => visit.method === 'put')).toMatchObject({ path: '/star', data: { ids: [1], on: true } })
})
