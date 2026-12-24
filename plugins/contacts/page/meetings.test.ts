import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { NOTHING, type FrameData, type Meetings } from './shared/types.ts'

const book = { id: 'b1', name: 'Contacts', description: '', colour: '#427bfa', role: 'owner' as const, owner: 'Anna', usual: true, count: 1, shares: [] }
const frame: FrameData = { books: [book], labels: [], prefs: { sort: 'first', columns: ['email'] }, loading: false, total: 1, undo: null }
const fields = { ...NOTHING, name: 'Ida Lund', emails: [{ label: 'work', value: 'ida@example.com' }] }
const person = { id: 1, version: 'v1', book: 'b1', book_name: 'Contacts', can_write: true, fields, photo: false, updated_at: '2026-01-01T00:00:00Z', reference: '/person?book=b1&uid=u1', damaged: false, hidden: false }

const open = (meetings: Meetings | null) =>
  openPage({
    view: 'Person',
    data: JSON.parse(JSON.stringify({ frame, person })),
    visit: ({ path }) => {
      if (path === '/c/1/mail') return { value: { letters: [], numbers: [] } }
      return meetings === null ? { errors: { call: 'failed 403' } } : { value: meetings }
    },
  })

test('the meetings with a person stand on their page, a whole day without a time', async () => {
  const fair = { uid: 'a', title: 'Harbour fair', place: 'Lunau', at: '2027-01-05T00:00:00Z', whole_day: true }
  const page = await open({ coming: [fair, { ...fair, uid: 'b', title: '' }], past: [] })
  expect(page.find('ListItem', 'Harbour fair').props).toMatchObject({ description: 'Lunau', meta: 'Jan 5, 2027' })
  expect(page.find('ListItem', 'No title')).toBeTruthy()
  expect(page.all('Section').map((section) => section.props.title)).toContain('Next meetings')
  expect(page.all('Section').map((section) => section.props.title)).not.toContain('Last meetings')
})

test('without a calendar the page of a person says nothing about it', async () => {
  const page = await open(null)
  expect(page.all('Section').map((section) => section.props.title)).not.toContain('Next meetings')
  expect(page.all('Toast')).toHaveLength(0)
})
