import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { countsIn, repositoryIn } from '../screens/coding.ts'
import '../index.tsx'

const desk = { id: 7, title: 'Harbour', main: 'main.tex', role: 'owner', me: 'user:1', entries: [], remarks: [], saved: 0, left_out: 0, past: [], has_code: true }
const linked = { page: 'https://github.com/harbour/thesis', server: 'github.com', branch: 'main', at: '2026-12-01T10:00:00Z', has_key: true, is_fetched: true, changed: [{ path: 'main.tex', what: 'changed' }] }

test('an answer of the server is taken only in the known form', () => {
  expect(repositoryIn(null)).toBeNull()
  expect(repositoryIn({ page: 4, changed: 'x' })).toEqual({ page: '', server: '', branch: '', at: null, hasKey: false, isFetched: false, changed: [] })
  expect(countsIn({ taken: 'many', conflicts: [4, 'a.tex'] })).toMatchObject({ taken: 0, conflicts: ['', 'a.tex'] })
})

test('nothing of repositories stands where they are not allowed', async () => {
  const page = await openPage({ view: 'Projects', data: { query: '', projects: [], has_code: false } })
  expect(JSON.stringify(page.find('NavAction').props)).not.toContain('GitHub')
  page.close()
})

test('a repository is entered on the first page', async () => {
  const wrong = 'This server is not known here'
  const page = await openPage({ view: 'Projects', data: { query: '', projects: [], has_code: true }, visit: ({ path }) => (path === '/projects/code' ? { errors: { '': wrong } } : {}) })
  await page.fire(page.find('NavAction'), 'choose', 'code')
  await page.fire(page.find('TextField', 'Address of the repository'), 'change', 'https://git.example/a/b')
  await page.fire(page.find('TextField', 'Your key'), 'change', 'abc')
  await page.press(page.find('Button', 'Bring in'))
  expect(page.visits.find(({ path }) => path === '/projects/code')).toMatchObject({ method: 'post', data: { page: 'https://git.example/a/b', branch: '', key: 'abc' } })
  expect(JSON.stringify(page.all('Text'))).toContain(wrong)
  page.close()
})

test('whoever does not own the project cannot connect it', async () => {
  const page = await openPage({ view: 'Desk', data: { ...desk, role: 'edit' }, visit: () => ({ value: null }) })
  await page.fileBar().press('code')
  expect(page.all('TextField')).toEqual([])
  expect(JSON.stringify(page.all('Text'))).toContain('Its owner can connect it')
  page.close()
})

test('a connected project shows what changed here', async () => {
  const page = await openPage({ view: 'Desk', data: desk, visit: ({ path }) => (path === '/projects/7/code' ? { value: linked } : {}) })
  await page.fileBar().press('code')
  expect(page.find('ListItem', 'main.tex')).toBeTruthy()
  expect(page.find('Button', 'Send changes').props.disabled).toBe(true)
  await page.fire(page.find('TextField', 'What has changed?'), 'change', 'Second draft')
  expect(page.find('Button', 'Send changes').props.disabled).toBe(false)
  page.close()
})
