import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { noteIn, toldIn, wishIn } from '../screens/heard.ts'
import '../index.tsx'

const row = { id: 7, title: 'Harbour report', owner: 'ada', is_mine: true, role: 'owner', starred: false, archived: false, tags: [], changed_at: '2026-12-01T10:00:00Z', changed_by: 'ada', trashed: false }

test('the list shows projects and the ways to begin', async () => {
  const page = await openPage({ view: 'Projects', data: { query: '', projects: [row, { ...row, id: 8, title: 'Old letter', trashed: true }] } })
  const names = page.all('ListItem').map(({ props }) => props.title)
  expect(names).toContain('Harbour report')
  expect(names).toContain('Thesis')
  expect(names).not.toContain('Old letter')
  page.close()
})

test('a new project begins from a template by one press', async () => {
  const page = await openPage({ view: 'Projects', data: { query: '', projects: [] }, locale: 'de' })
  await page.press(page.find('ListItem', 'Brief'))
  expect(page.visits[0]).toMatchObject({ method: 'post', path: '/projects', data: { template: 'letter' } })
  page.close()
})

test('what the editor says is taken only in the known form', () => {
  expect(toldIn({ state: 'offline', busy: true, undo: 'yes' })).toMatchObject({ state: 'offline', busy: true, undo: false })
  expect(toldIn(null).state).toBe('saved')
  expect(wishIn({ kind: 'burn', id: 4 })).toMatchObject({ kind: 'none', id: '' })
  expect(wishIn({ kind: 'add', path: 'a.tex' })).toMatchObject({ kind: 'add', path: 'a.tex', folder: false, uploads: [] })
})

test('a remark of the editor is taken only in the known form', () => {
  expect(noteIn({ key: 'a', do: 'burn', id: '4' })).toMatchObject({ act: 'none' })
  expect(noteIn({ key: 'a', do: 'add', entry: '7', from: 3, to: 5, put: null, body: 'Which?', more: 'x' })).toEqual({ key: 'a', act: 'add', remark: '', body: { entry: 7, from: 3, to: 5, body: 'Which?' } })
})
